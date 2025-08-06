use crate::{Tokenizer, Token};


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
            match token.lexeme.as_str() {
                "true" => println!("true"),
                "false" => println!("false"),
                "nil" => println!("nil"),
                _ => return Err(format!("unexpected {}", token.lexeme))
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
