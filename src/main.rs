use std::env;
use std::fs;
use std::io::{self, Write};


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


fn get_token_type(c: &str) -> TokenType {
    match c {
        "(" => TokenType::LEFT_PAREN,
        ")" => TokenType::RIGHT_PAREN,
        "{" => TokenType::LEFT_BRACE,
        "}" => TokenType::RIGHT_BRACE,
        "[" => TokenType::LEFT_BRACKET,
        "]" => TokenType::RIGHT_BRACKET,
        "," => TokenType::COMMA,
        "." => TokenType::DOT,
        ";" => TokenType::SEMICOLON,
        "-" => TokenType::MINUS,
        "+" => TokenType::PLUS,
        "*" => TokenType::STAR,
        _ => TokenType::UNKNOWN
    }
}


fn process_file(command: &str, filename: &str) {
    match command {
        "tokenize" => {
            // You can use print statements as follows for debugging, they'll be visible when running tests.
            writeln!(io::stderr(), "Logs from your program will appear here!").unwrap();

            let file_contents = fs::read_to_string(filename).unwrap_or_else(|_| {
                writeln!(io::stderr(), "Failed to read file {}", filename).unwrap();
                String::new()
            });

            // Uncomment this block to pass the first stage
            if !file_contents.is_empty() {
                let chars = file_contents.chars().collect::<Vec<char>>();
                for char in chars {
                    println!("{:?} {} null", get_token_type(char.to_string().as_ref()), char);
                }
                println!("EOF  null");
            } else {
                panic!("Scanner not implemented");
            }
        }
        _ => {
            writeln!(io::stderr(), "Unknown command: {}", command).unwrap();
            return;
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        writeln!(io::stderr(), "Usage: {} tokenize <filename>", args[0]).unwrap();
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    process_file(command, filename);
}
