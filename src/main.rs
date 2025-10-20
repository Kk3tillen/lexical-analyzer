mod lexer;
use lexer::next_token;
use std::io::{self, Write};

fn main() {
    println!("=== Lexical Analyzer ===");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input_line = String::new();
        match io::stdin().read_line(&mut input_line) {
            Ok(_) => {
                let input_trimmed = input_line.trim();

                // Comando de saída
                if input_trimmed == "exit" || input_trimmed == "quit" {
                    println!("=== Lexical Analyzer terminated ===");
                    break;
                }

                let mut input = input_trimmed;
                let mut index = 0;

                if input.is_empty() {
                    continue; 
                }

                loop {
                    match next_token(input, index) {
                        Ok((pos, token, rest, new_index)) => {
                            println!("'{token}' -> ({pos})");
                            input = rest;
                            index = new_index;
                        }
                        Err(None) => {
                            // Fim da entrada
                            break;
                        }
                        Err(Some(pos)) => {
                            println!("Error at position {pos}");
                        
                            if !input.is_empty() {
                                let first_char_len = input.chars().next().unwrap().len_utf8();
                                input = &input[first_char_len..];
                                index += 1;
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
            Err(error) => {
                eprintln!("Failed to read input: {}", error);
                break;
            }
        }
        println!("Type an expression to analyze (or 'exit'/'quit' to leave)");
    }
}