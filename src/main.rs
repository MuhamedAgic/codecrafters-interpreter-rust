mod tokenizer;
mod parser;

pub use tokenizer::*;
pub use parser::*;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::exit;

// The scanner takes in raw source code as a series of characters and groups it into
// a series of chunks we call tokens.
// These are the meaningful “words” and “punctuation” that make up the language’s grammar.

//  Each of these blobs of characters is called a lexeme.




fn process_file(command: &str, filename: &str) -> Result<(), String> {
    match command {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            if file_contents.is_empty() {
                println!("EOF  null");
                return Ok(())
            }

            let mut error = false;
            let mut scanner = Tokenizer::new(file_contents.clone());
            for (line_nr, line) in file_contents.lines().enumerate() {
                // reset func?
                scanner.tokens.clear(); // elke token heeft een line dus dit is misschien niet nodig
                scanner.source = line.chars().collect();
                scanner.line = line_nr as u32 + 1;
                scanner.curr_char_idx = 0;
                scanner.start = 0;
                if let Err(error_msg) = scanner.scan() {
                   error = true;
                }

                for token in scanner.tokens.iter() {
                    if token.token_type == TokenType::Comment {
                        break; // ignore rest of the line
                    }
                    println!("{}", token);
                }
            }

            scanner.add_token(TokenType::Eof, "EOF", "null");

            if error {
                return Err(format!("Error while scanning file {}", filename));
            }
            Ok(())
        }
        "parse" => {
            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            if file_contents.is_empty() {
                println!("EOF  null");
                return Ok(())
            }

            let mut error = false;
            let mut scanner = Tokenizer::new(file_contents.clone());
            for (line_nr, line) in file_contents.lines().enumerate() {
                // reset func?
                scanner.tokens.clear(); // elke token heeft een line dus dit is misschien niet nodig
                scanner.source = line.chars().collect();
                scanner.line = line_nr as u32 + 1;
                scanner.curr_char_idx = 0;
                scanner.start = 0;
                if let Err(error_msg) = scanner.scan() {
                    error = true;
                }
            }

            scanner.add_token(TokenType::Eof, "EOF", "null");

            let mut parser = Parser::new(scanner);
            parser.parse();
            // if parse_result.is_err() {
            //     return Err(format!("Error while parsing file {}", filename));
            // }
            Ok(())
        },
        _ => {
            Err(format!("Unknown command {}", command))
        }
    }
}


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        exit(1);
    }

    let command = &args[1];
    let filename = &args[2];

    if let Err(result) = process_file(command, filename) {
        eprintln!("{}", result);
        exit(65);
    }

    exit(0);
}
