# Rust Password Generator

A secure, configurable password generator written in Rust with both CLI and interactive modes.

## Features

- Configurable password length (default: 16-20 characters)
- Toggle character types (uppercase, lowercase, numbers, symbols)
- Ensure at least one character from each selected type
- Option to exclude ambiguous characters (0, O, o, l, 1, I)
- Generate multiple passwords at once
- Both CLI and interactive modes

## Installation

```bash
git clone https://github.com/J-716/rust-password-generator.git
cd rust-password-generator
cargo build --release
```

## Usage

### Interactive Mode
Run without arguments to enter interactive mode:
```bash
./target/release/rust-password-generator
```

### CLI Mode
```bash
# Basic usage with default settings
./target/release/rust-password-generator

# Custom length and character types
./target/release/rust-password-generator --length 24 --uppercase --lowercase --numbers --symbols

# Generate multiple passwords
./target/release/rust-password-generator --count 5

# Exclude ambiguous characters
./target/release/rust-password-generator --exclude-ambiguous

# Exclude specific character types
./target/release/rust-password-generator --no-symbols --no-numbers
```

## Options

- `-l, --length <LENGTH>`: Password length (default: random 16-20)
- `-c, --count <COUNT>`: Number of passwords to generate (default: 1)
- `--uppercase`: Include uppercase letters
- `--lowercase`: Include lowercase letters
- `--numbers`: Include numbers
- `--symbols`: Include symbols
- `--exclude-ambiguous`: Exclude ambiguous characters (0, O, o, l, 1, I)
- `--no-uppercase`: Exclude uppercase letters
- `--no-lowercase`: Exclude lowercase letters
- `--no-numbers`: Exclude numbers
- `--no-symbols`: Exclude symbols

## Security

This tool uses Rust's cryptographically secure random number generator (`rand` crate) to ensure password security.
