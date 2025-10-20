# 🦀 Lexical Analyzer

A simple lexical analyzer (lexer) written in Rust that tokenizes mathematical expressions.

## Features

- **Token Recognition**: Identifies numbers and operators
- **Error Recovery**: Continues analysis even after encountering invalid characters
- **Position Tracking**: Reports exact position of each token and error
- **Interactive Mode**: REPL-style interface for testing expressions
- **UTF-8 Support**: Handles special characters like 🦀 and 🐧

## Supported Tokens

| Token Type | Description | Examples |
|------------|-------------|----------|
| **NUMBER** | Sequence of digits | `0`, `123`, `456` |
| **OPERATOR** | Arithmetic operators | `+`, `-`, `*`, `/` |
| **SPECIAL** | Penguin operator | `🐧` |

### Special Characters

- `🦀` (crab): Ignored/skipped during analysis
- Whitespace: Automatically skipped

## Installation

Make sure you have Rust installed. Then clone and build:

```bash
git clone https://github.com/Kk3tillen/lexical-analyzer.git
cd lexical-analyzer
```

## Usage

### Running the Analyzer

```bash
cargo run
```

### Interactive Mode

```
=== Lexical Analyzer ===
> 1+2*3
'1' -> (1)
'+' -> (2)
'2' -> (3)
'*' -> (4)
'3' -> (5)
Type an expression to analyze (or 'exit'/'quit' to leave)
>
```

### Exiting

Type `exit` or `quit` to terminate the program:

```
> exit
=== Lexical Analyzer terminated ===
```

## Project Structure

```
.
├── src/
│   ├── main.rs      # Interactive REPL and main loop
│   └── lexer.rs     # Lexical analysis logic
├── Cargo.toml
└── README.md
```


## Author

| [![kézia ketillen santos lima](https://avatars3.githubusercontent.com/u/88369589?s=100&v=4)](https://github.com/kk3tillen) |
| :---: |
| **kézia ketillen santos lima** |
---
