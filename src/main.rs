use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::exit;

// The scanner takes in raw source code as a series of characters and groups it into
// a series of chunks we call tokens.
// These are the meaningful “words” and “punctuation” that make up the language’s grammar.

//  Each of these blobs of characters is called a lexeme.


#[derive(Debug)]
struct Scanner {
    had_error: bool,
    tokens: Vec<Token>,
    source: Vec<char>,
    start: usize,
    curr: usize,
    line: u32
}


#[derive(Debug)]
struct Token {
    token_type: TokenType,
    lexeme: String,
    line: u32
}


#[derive(Debug)]
enum TokenType {
    // single char tokens
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two char tokens
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals
    Identifier,
    String,
    Number,

    // Keywords
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,
    Eof,
}


impl Scanner {
    fn new(content: String) -> Self {
        Self {
            had_error: false,
            tokens: Vec::new(),
            source: content.chars().collect(),
            start: 0,
            curr: 0,
            line: 1
        }
    }


    fn scan(&mut self) -> Result<(), String>{
        while self.curr < self.source.len() {
            self.get_next_token();
        }
        
        match self.had_error {
            false => Ok(()),
            true => Err(String::from("Scanning error")),
        }
    }

    fn get_next_char(&mut self) -> char {
        let curr_char = self.source[self.curr];
        self.curr += 1;
        curr_char
    }
    
    fn add_token(&mut self, token_type: TokenType) {
        let text = String::from_iter(&self.source[self.start..self.curr]);
        let token = Token {
            token_type: token_type,
            lexeme: text,
            line: self.line
        };
        self.tokens.push(token);
    }

    fn match_next(&mut self, expected: char) -> bool {
        if self.curr >= self.source.len() || expected != self.source[self.curr] {
            return false;
        }
        self.curr += 1;
        true
    }


    fn get_next_token(&mut self) {
        match self.get_next_char() {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            ';' => self.add_token(TokenType::Semicolon),
            ',' => self.add_token(TokenType::Comma),
            '+' => self.add_token(TokenType::Plus),
            '-' => self.add_token(TokenType::Minus),
            '*' => self.add_token(TokenType::Star),
            '!' => match self.match_next('=') {
                true => self.add_token(TokenType::BangEqual),
                false => self.add_token(TokenType::Bang),
            },
            '=' => match self.match_next('=') {
                true => self.add_token(TokenType::EqualEqual),
                false => self.add_token(TokenType::Equal),
            },
            '<' => match self.match_next('=') {
                true => self.add_token(TokenType::LessEqual),
                false => self.add_token(TokenType::Less),
            },
            '>' => match self.match_next('=') {
                true => self.add_token(TokenType::GreaterEqual),
                false => self.add_token(TokenType::Greater),
            },
            '/' => self.add_token(TokenType::Slash),
            '.' => self.add_token(TokenType::Dot),
            other_char => {
                self.report_error(
                    self.line,
                    format!("Unexpected character: {other_char}"),
                );
            }
        }
    }
    
    
    fn report_error(&mut self, line: u32, msg: String) {
        self.had_error = true;
        eprintln!("[line {line}] Error: {msg}");
    }
    
}


impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.token_type {
            TokenType::LeftParen => write!(f, "LEFT_PAREN ( null"),
            TokenType::RightParen => write!(f, "RIGHT_PAREN ) null"),
            TokenType::LeftBrace => write!(f, "LEFT_BRACE {{ null"),
            TokenType::RightBrace => write!(f, "RIGHT_BRACE }} null"),
            TokenType::Semicolon => write!(f, "SEMICOLON ; null"),
            TokenType::Comma => write!(f, "COMMA , null"),
            TokenType::Plus => write!(f, "PLUS + null"),
            TokenType::Minus => write!(f, "MINUS - null"),
            TokenType::Star => write!(f, "STAR * null"),
            TokenType::BangEqual => write!(f, "BANG_EQUAL != null"),
            TokenType::Equal => write!(f, "EQUAL = null"),
            TokenType::EqualEqual => write!(f, "EQUAL_EQUAL == null"),
            TokenType::LessEqual => write!(f, "LESS_EQUAL <= null"),
            TokenType::GreaterEqual => write!(f, "GREATER_EQUAL >= null"),
            TokenType::Less => write!(f, "LESS < null"),
            TokenType::Greater => write!(f, "GREATER > null"),
            TokenType::Slash => write!(f, "SLASH / null"),
            TokenType::Dot => write!(f, "DOT . null"),
            _ => write!(f, "unimplemented"),
        }
    }
}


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
            let mut scanner = Scanner::new(file_contents.clone());
            for (line_nr, line) in file_contents.lines().enumerate() {
                scanner.source = line.chars().collect();
                scanner.line = line_nr as u32 + 1;
                if let Err(error_msg) = scanner.scan() {
                   error = true; 
                }

                for token in scanner.tokens.iter() {
                    println!("{}", token);
                }
            }
            println!("EOF  null");
            
            if error {
                return Err(format!("Error while scanning file {}", filename));
            }
            Ok(())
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
