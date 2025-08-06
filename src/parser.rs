use crate::{Tokenizer, Token, TokenType};


// expression     → literal
//                | unary
//                | binary
//                | grouping ;
// 
// literal        → NUMBER | STRING | "true" | "false" | "nil" ;
// grouping       → "(" expression ")" ;
// unary          → ( "-" | "!" ) expression ;
// binary         → expression operator expression ;
// operator       → "==" | "!=" | "<" | "<=" | ">" | ">="
//                | "+"  | "-"  | "*" | "/" ;


pub struct Parser {
    tokenizer: Tokenizer
}



impl Parser {
    
    pub fn new(tokenizer: Tokenizer) -> Self {
        Self {tokenizer}
    }
    
    pub fn parse(&mut self) -> Result<(), String> {
        self.tokenizer.scan()?;
        for token in self.tokenizer.tokens.iter() {
            match token.token_type {
                TokenType::Number => println!("{}", token.literal),
                TokenType::This => println!("{}", token.lexeme),
                TokenType::Nil => println!("{}", token.lexeme),
                TokenType::True => println!("{}", token.lexeme),
                TokenType::False => println!("{}", token.lexeme),
                TokenType::String => println!("{}", token.lexeme),
                TokenType::Identifier => println!("{}", token.lexeme),
                TokenType::LeftBrace => println!("{}", token.lexeme),
                TokenType::RightBrace => println!("{}", token.lexeme),
                TokenType::LeftParen => println!("{}", token.lexeme),
                TokenType::RightParen => println!("{}", token.lexeme),
                TokenType::Semicolon => println!("{}", token.lexeme),
                TokenType::Comma => println!("{}", token.lexeme),
                TokenType::Dot => println!("{}", token.lexeme),
                TokenType::Minus => println!("{}", token.lexeme),
                TokenType::Plus => println!("{}", token.lexeme),
                TokenType::Bang => println!("{}", token.lexeme),
                TokenType::BangEqual => println!("{}", token.lexeme),
                TokenType::Equal => println!("{}", token.lexeme),
                TokenType::EqualEqual => println!("{}", token.lexeme),
                TokenType::Greater => println!("{}", token.lexeme),
                TokenType::GreaterEqual => println!("{}", token.lexeme),
                TokenType::Less => println!("{}", token.lexeme),
                TokenType::LessEqual => println!("{}", token.lexeme),

                _ => return Err("Error while parsing".to_string())
                
            }
        }
        Ok(())
    }
    
    
}


// enum Expression {
//     
// }
// 
// struct BinaryExpression {
//     left: Expression,
//     token: Token,
//     right: Expression
// }
// 
// struct Grouping {
//     expression: Expression,
// }
// 
// struct Literal {
//     token: Token,
// }
// 
// struct Unary {
//     token: Token,
//     right: Expression
// }
