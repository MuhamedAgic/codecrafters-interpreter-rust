use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::exit;
// The scanner takes in raw source code as a series of characters and groups it into
// a series of chunks we call tokens.
// These are the meaningful “words” and “punctuation” that make up the language’s grammar.

//  Each of these blobs of characters is called a lexeme.

#[derive(Debug)]
struct LoxInterpreter {
    scanner: Scanner,
    had_error: bool
}


#[derive(Debug)]
struct Scanner {
    filename: String,
    tokens: Vec<Token>
}


#[derive(Debug)]
struct Token {
    token_type: TokenType,
    lexeme: String,
    line: usize
}


#[derive(Debug)]
enum TokenType {
    // single char tokens
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    LEFT_BRACKET,
    RIGHT_BRACKET,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // one or two char tokens
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,

    // literals
    IDENTIFIER,
    STRING,
    NUMBER,

    // keywords
    AND,
    CLASS,
    ELSE,
    FALSE,
    FUNCTION,
    FOR,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,

    // other
    EOF,
    UNKNOWN // for now
}


fn get_token_type(c: &str) -> Result<TokenType, String> {
    match c {
        "(" => Ok(TokenType::LEFT_PAREN),
        ")" => Ok(TokenType::RIGHT_PAREN),
        "{" => Ok(TokenType::LEFT_BRACE),
        "}" => Ok(TokenType::RIGHT_BRACE),
        // "[" => Ok(TokenType::LEFT_BRACKET),
        // "]" => Ok(TokenType::RIGHT_BRACKET),
        "," => Ok(TokenType::COMMA),
        "." => Ok(TokenType::DOT),
        ";" => Ok(TokenType::SEMICOLON),
        "-" => Ok(TokenType::MINUS),
        "+" => Ok(TokenType::PLUS),
        "*" => Ok(TokenType::STAR),
        "/" => Ok(TokenType::SLASH),
        _ => Err(format!("Unknown token type {}", c))
    }
}


fn process_file(command: &str, filename: &str) -> Result<(), String> {
    match command {
        "tokenize" => {
            let mut errors_present = false;
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            if file_contents.is_empty() {
                return Ok(())
                // println!("EOF  null");
            }

            for (line_nr, line) in file_contents.lines().enumerate() {
                let chars = file_contents.chars().collect::<Vec<char>>();
                for char in chars {
                    if let Ok(token_type) = get_token_type(char.to_string().as_ref()) {
                        println!("{:?} {} null", token_type, char);
                    } else {
                        eprintln!("[line {}] Error: Unexpected character: {}", line_nr + 1, char);
                        errors_present = true;
                    }
                }
                println!("EOF  null");
            }
            if errors_present {
                Err(format!("Failed to tokenize file {}", filename))
            } else {
                Ok(())
            }
        }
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
