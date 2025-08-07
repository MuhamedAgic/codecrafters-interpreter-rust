use std::collections::HashMap;
use std::io::Write;
use once_cell::sync::Lazy;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum TokenType {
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

    // other
    Comment
}

pub static RESERVED_KEYWORDS: Lazy<HashMap<&'static str, TokenType>> = Lazy::new(|| {
    use TokenType::*;
    let mut m = HashMap::new();
    m.insert("and", And);
    m.insert("class", Class);
    m.insert("else", Else);
    m.insert("false", False);
    m.insert("for", For);
    m.insert("fun", Fun);
    m.insert("if", If);
    m.insert("nil", Nil);
    m.insert("or", Or);
    m.insert("print", Print);
    m.insert("return", Return);
    m.insert("super", Super);
    m.insert("this", This);
    m.insert("true", True);
    m.insert("var", Var);
    m.insert("while", While);
    m
});

#[derive(Debug)]
pub struct Tokenizer {
    pub had_error: bool,
    pub tokens: Vec<Token>,
    pub source: Vec<char>,
    pub start: usize,
    pub curr_char_idx: usize,
    pub line: u32
}


#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub line: u32,
    pub char_pos: u32, // char pos in line
    pub literal: String
}

fn get_numeric_literal(number_lexeme: &str) -> String {
    let mut literal = String::new();
    if number_lexeme.chars().all(|c| c.is_ascii_digit()) {
        literal = format!("{}.0", number_lexeme);
    } else {
        if number_lexeme.contains(".") {
            if let Some((first, second)) = number_lexeme.split_once('.') {
                let trimmed_frac = second.trim_end_matches('0');
                if second.chars().all(|c| c == '0') || trimmed_frac.is_empty() {
                    literal = format!("{}.0", first);
                } else {
                    literal = format!("{}.{}", first, trimmed_frac);
                }
            }
        } else {
            literal = number_lexeme.to_string();
        }
    }
    literal
}

impl Tokenizer {
    pub fn new(content: String) -> Self {
        Self {
            had_error: false,
            tokens: Vec::new(),
            source: content.chars().collect(),
            start: 0,
            curr_char_idx: 0,
            line: 1
        }
    }


    pub fn scan(&mut self) -> Result<(), String>{
        while self.curr_char_idx < self.source.len() {
            self.get_next_token();
        }
        self.add_token(TokenType::Eof, "EOF", "null");
        match self.had_error {
            false => Ok(()),
            true => Err(String::from("Scanning error")),
        }
    }

    fn get_next_char(&mut self) -> Option<char> {
        if self.curr_char_idx >= self.source.len() {
            return None;
        }

        let curr_char = self.source[self.curr_char_idx];
        self.curr_char_idx += 1;
        Some(curr_char)
    }

    fn add_token(&mut self, token_type: TokenType, lexeme_text: &str, literal_text: &str) {
        let token = Token {
            token_type: token_type,
            lexeme: lexeme_text.to_string(),
            line: self.line,
            char_pos: self.curr_char_idx as u32,
            literal: literal_text.to_string()
        };
        self.tokens.push(token);
    }

    fn match_next(&mut self, expected: char) -> Option<bool> {
        if self.curr_char_idx >= self.source.len() {
            return None;
        }

        if expected != self.source[self.curr_char_idx] {
            return Some(false);
        }
        self.curr_char_idx += 1;
        Some(true)
    }


    fn add_numeric_token(&mut self, start_char: char) {
        let mut number = String::from(start_char);
        let mut dot_count = 0;
        loop {
            if self.curr_char_idx >= self.source.len() {
                let literal = get_numeric_literal(&number);
                self.add_token(TokenType::Number, &number, &literal);
                break;
            }
            let current_char = self.source[self.curr_char_idx];
            if current_char.is_ascii_digit() || current_char == '.' {
                if current_char == '.' {
                    dot_count += 1;
                }
                if dot_count > 1 {
                    let literal = get_numeric_literal(&number);
                    self.add_token(TokenType::Number, &number, &literal);
                    break; // cant have more than 1 dot in number, and dont consume this dot
                }
                number.push(current_char);
                self.curr_char_idx += 1;
            } else {
                let literal = get_numeric_literal(&number);
                self.add_token(TokenType::Number, &number, &literal);
                break;
            }
        }
    }
    
    fn add_string_token(&mut self) {
        let mut string = String::new();
        loop {
            if self.curr_char_idx >= self.source.len() {
                self.report_error(self.line, "Unterminated string.".to_string());
                break;
            }

            let current_char = self.source[self.curr_char_idx];

            if current_char == '"' {
                self.curr_char_idx += 1; // consume closing quote
                self.add_token(TokenType::String, &string, &string);
                break;
            } else {
                string.push(current_char);
                self.curr_char_idx += 1;
            }
        }
    }

    fn add_identifier_token(&mut self, first_char: char) {
        let mut identifier = String::from(first_char);
        loop {
            if self.curr_char_idx >= self.source.len() {
                break;
            }

            let current_char = self.source[self.curr_char_idx];

            if current_char.is_alphanumeric() || current_char == '_' {
                identifier.push(current_char);
                self.curr_char_idx += 1;
            } else {
                break;
            }
        }
        if !identifier.is_empty() && identifier.chars().all(|c| c.is_alphanumeric() || c == '_') {
            if let Some(&keyword_token) = RESERVED_KEYWORDS.get(identifier.as_str()) {
                self.add_token(keyword_token, &identifier, "null");
            } else {
                self.add_token(TokenType::Identifier, &identifier, "null");
            }
        } else {
            self.report_error(self.line, format!("Unexpected character: {identifier}"));
        }
    }

    fn get_next_token(&mut self) {
        let next_char = self.get_next_char();
        match  next_char {
            Some('(') => self.add_token(TokenType::LeftParen, "(", "null"),
            Some(')') => self.add_token(TokenType::RightParen, ")", "null"),
            Some('{') => self.add_token(TokenType::LeftBrace, "{", "null"),
            Some('}') => self.add_token(TokenType::RightBrace, "}", "null"),
            Some(';') => self.add_token(TokenType::Semicolon, ";", "null"),
            Some(',') => self.add_token(TokenType::Comma, ",","null"),
            Some('+') => self.add_token(TokenType::Plus, "+", "null"),
            Some('-') => self.add_token(TokenType::Minus, "-", "null"),
            Some('*') => self.add_token(TokenType::Star, "*", "null"),
            Some('.') => self.add_token(TokenType::Dot, ".", "null"),
            Some('0'..='9') => self.add_numeric_token(next_char.unwrap()),
            Some('"') => self.add_string_token(),
            Some('!') => match self.match_next('=').unwrap_or(false) {
                true => self.add_token(TokenType::BangEqual, "!=", "null"),
                false => self.add_token(TokenType::Bang, "!", "null"),
            },
            Some('=') => match self.match_next('=').unwrap_or(false) {
                true => self.add_token(TokenType::EqualEqual, "==", "null"),
                false => self.add_token(TokenType::Equal, "=", "null"),
            },
            Some('<') => match self.match_next('=').unwrap_or(false) {
                true => self.add_token(TokenType::LessEqual, "<=", "null"),
                false => self.add_token(TokenType::Less, "<", "null"),
            },
            Some('>') => match self.match_next('=').unwrap_or(false) {
                true => self.add_token(TokenType::GreaterEqual, ">=", "null"),
                false => self.add_token(TokenType::Greater, ">", "null"),
            },
            Some('/') => match self.match_next('/').unwrap_or(false) {
                true => self.add_token(TokenType::Comment, "//", "null"),
                false => self.add_token(TokenType::Slash, "/", "null"),
            },
            Some(other_char) => {
                if other_char.is_ascii_whitespace() {
                    return; // ignore whitespace
                }

                if let Some(token) = self.tokens.iter().find(|t| t.token_type == TokenType::Comment) {
                    if self.curr_char_idx < token.char_pos as usize {
                        // if an unexpected token is found before the comment
                        self.report_error(
                            self.line,
                            format!("Unexpected character: {other_char}"),
                        );
                    }
                } else {
                    // scan for identifiers
                    self.add_identifier_token(other_char);
                }
            },
            None => {
                eprintln!("Could not get next char :(");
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
            TokenType::LeftParen => write!(f, "LEFT_PAREN {} null", self.lexeme),
            TokenType::RightParen => write!(f, "RIGHT_PAREN {} null", self.lexeme),
            TokenType::LeftBrace => write!(f, "LEFT_BRACE {} null", self.lexeme),
            TokenType::RightBrace => write!(f, "RIGHT_BRACE {} null", self.lexeme),
            TokenType::Semicolon => write!(f, "SEMICOLON {} null", self.lexeme),
            TokenType::Comma => write!(f, "COMMA {} null", self.lexeme),
            TokenType::Plus => write!(f, "PLUS {} null", self.lexeme),
            TokenType::Minus => write!(f, "MINUS {} null", self.lexeme),
            TokenType::Star => write!(f, "STAR {} null", self.lexeme),
            TokenType::Bang => write!(f, "BANG {} null", self.lexeme),
            TokenType::BangEqual => write!(f, "BANG_EQUAL {} null", self.lexeme),
            TokenType::Equal => write!(f, "EQUAL {} null", self.lexeme),
            TokenType::EqualEqual => write!(f, "EQUAL_EQUAL {} null", self.lexeme),
            TokenType::LessEqual => write!(f, "LESS_EQUAL {} null", self.lexeme),
            TokenType::GreaterEqual => write!(f, "GREATER_EQUAL {} null", self.lexeme),
            TokenType::Less => write!(f, "LESS {} null", self.lexeme),
            TokenType::Greater => write!(f, "GREATER {} null", self.lexeme),
            TokenType::Slash => write!(f, "SLASH {} null", self.lexeme),
            TokenType::Dot => write!(f, "DOT {} null", self.lexeme),
            TokenType::String => write!(f, "STRING \"{}\" {}", self.lexeme, self.lexeme),
            TokenType::Identifier => write!(f, "IDENTIFIER {} null", self.lexeme),
            TokenType::And => write!(f, "AND {} null", self.lexeme),
            TokenType::Class => write!(f, "CLASS {} null", self.lexeme),
            TokenType::Else => write!(f, "ELSE {} null", self.lexeme),
            TokenType::False => write!(f, "FALSE {} null", self.lexeme),
            TokenType::For => write!(f, "FOR {} null", self.lexeme),
            TokenType::Fun => write!(f, "FUN {} null", self.lexeme),
            TokenType::If => write!(f, "IF {} null", self.lexeme),
            TokenType::Nil => write!(f, "NIL {} null", self.lexeme),
            TokenType::Or => write!(f, "OR {} null", self.lexeme),
            TokenType::Print => write!(f, "PRINT {} null", self.lexeme),
            TokenType::Return => write!(f, "RETURN {} null", self.lexeme),
            TokenType::Super => write!(f, "SUPER {} null", self.lexeme),
            TokenType::This => write!(f, "THIS {} null", self.lexeme),
            TokenType::True => write!(f, "TRUE {} null", self.lexeme),
            TokenType::Var => write!(f, "VAR {} null", self.lexeme),
            TokenType::While => write!(f, "WHILE {} null", self.lexeme),
            TokenType::Number => write!(f, "NUMBER {} {}", self.lexeme, self.literal),
            TokenType::Eof => write!(f, "{}  {}", self.lexeme, self.literal),
            _ => write!(f, "unimplemented"),
        }
    }
}
