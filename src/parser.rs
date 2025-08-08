use crate::{Tokenizer, Token, TokenType};
use std::process::exit;

// The grammar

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
    tokenizer: Tokenizer,
    current: usize
}



impl Parser {

    pub fn new(tokenizer: Tokenizer) -> Self {
        Self {tokenizer, current: 0}
    }

    // Current token or None at end
    fn peek(&self) -> Option<&Token> {
        self.tokenizer.tokens.get(self.current)
    }

    // Advance and get current
    fn advance(&mut self) -> Option<&Token> {
        if self.current < self.tokenizer.tokens.len() {
            self.current += 1;
        }
        self.previous()
    }

    fn previous(&self) -> Option<&Token> {
        if self.current > 0 && self.current <= self.tokenizer.tokens.len() {
            return Some(&self.tokenizer.tokens[self.current - 1]);
        }
        None
    }

    // Match and consume a token type
    fn match_token_advance(&mut self, types: &[TokenType]) -> bool {
        if let Some(token) = self.peek() {
            if types.contains(&token.token_type) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn check_token(&mut self, types: &[TokenType]) -> bool {
        if let Some(token) = self.peek() {
            return types.contains(&token.token_type)
        }
        false
    }

    fn is_at_end(&self) -> bool {
        return self.peek().unwrap().token_type == TokenType::Eof;
    }

    pub fn consume(&mut self, token_type: TokenType, message: &str) -> Token {
        if self.check_token(&[token_type]) {
            return self.advance().unwrap().clone();
        }
        panic!("Error consuming: {}", message);
    }

    // pub fn synchronize(&mut self) {
    //     self.advance();
    //
    //     while !self.is_at_end() {
    //         if self.previous().unwrap().token_type == TokenType::Semicolon {
    //             return;
    //         }
    //
    //         match self.peek().unwrap().token_type {
    //             TokenType::Class
    //              ...
    //       }
    //
    //         self.advance();
    //     }
    // }


    pub fn primary(&mut self) -> Option<ExpressionType> {
        if self.match_token_advance(&[TokenType::False]) {
            return Some(ExpressionType::LiteralExpression {
                value: Token {
                    token_type: TokenType::False,
                    line: 0,
                    char_pos: 0,
                    lexeme: "false".to_string(),
                    literal: "null".to_string()
                }
            });
        }
        if self.match_token_advance(&[TokenType::True]) {
            return Some(ExpressionType::LiteralExpression {
                value: Token {
                    token_type: TokenType::True,
                    line: 0,
                    char_pos: 0,
                    lexeme: "true".to_string(),
                    literal: "null".to_string()
                }
            });
        }
        if self.match_token_advance(&[TokenType::Nil]) {
            return Some(ExpressionType::LiteralExpression {
                value: Token {
                    token_type: TokenType::Nil,
                    line: 0,
                    char_pos: 0,
                    lexeme: "nil".to_string(),
                    literal: "null".to_string()
                }
            });
        }
        if self.match_token_advance(&[TokenType::Number, TokenType::String]) {
            return Some(ExpressionType::LiteralExpression {
                value: self.previous().unwrap().clone()
            });
        }
        if self.match_token_advance(&[TokenType::LeftParen]) {
            if let Some(expression) = self.expression() {
                self.consume(TokenType::RightParen, "consuming right parentheses");
                return Some(ExpressionType::GroupingExpression {
                    expression: Box::new(expression)
                });
            } else {
                return None;
            }
        }
        eprintln!("[line {}] Error at '{}': Expected expression.",
                  self.tokenizer.tokens.get(self.current).unwrap().line,
                  self.tokenizer.tokens.get(self.current).unwrap().lexeme);
        
        exit(65);

        None
    }

    pub fn unary(&mut self) -> Option<ExpressionType> {
        if self.match_token_advance(&[TokenType::Bang, TokenType::Minus]) {
            let operator = self.previous().unwrap().clone();
            let right = self.unary().unwrap();
            return Some(ExpressionType::UnaryExpression {
                operator: operator.clone(),
                right: Box::new(right)
            });
        }
        return self.primary();
    }

    pub fn factor(&mut self) -> Option<ExpressionType> {
        let mut expression = self.unary();
        while self.match_token_advance(&[TokenType::Slash, TokenType::Star]) {
            let operator = self.previous().unwrap().clone();
            let right = self.unary();
            expression = Some(ExpressionType::BinaryExpression {
                left: Box::new(expression.clone().unwrap()),
                operator: operator,
                right: Box::new(right.clone().unwrap())
            });
        }
        expression
    }


    pub fn term(&mut self) -> Option<ExpressionType> {
        let mut expression = self.factor()?;
        while self.match_token_advance(&[TokenType::Minus, TokenType::Plus]) {
            let operator = self.previous().unwrap().clone();
            let right = self.factor()?;
            expression = Some(ExpressionType::BinaryExpression {
                left: Box::new(expression.clone()),
                operator: operator,
                right: Box::new(right.clone())
            })?;
        }
        Some(expression)
    }



    pub fn comparison(&mut self) -> Option<ExpressionType> {
        let mut expression = self.term();
        while self.match_token_advance(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
            let operator = self.previous()?.clone();
            let right = self.term()?;
            expression = Some(ExpressionType::BinaryExpression {
                left: Box::new(expression.clone()?),
                operator: operator,
                right: Box::new(right)
            });
        }
        expression
    }


    pub fn equality(&mut self) -> Option<ExpressionType> {
        // Note that if the parser never encounters an equality operator, then it never enters the loop.
        // In that case, the equality() method effectively calls and returns comparison().
        // In that way, this method matches an equality operator **or anything of higher precedence**.

        let mut expression = self.comparison();
        while self.match_token_advance(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let operator = self.previous()?.clone();
            let right = self.comparison();
            expression = Some(ExpressionType::BinaryExpression {
                left: Box::new(expression.clone()?),
                operator: operator,
                right: Box::new(right.clone()?)
            });
        }
        expression
    }


    pub fn expression(&mut self) -> Option<ExpressionType> {
        return self.equality();
    }


    pub fn parse(&mut self) {
        if let Some(expr) = self.expression() {
            print_expr(&expr);
        }
    }
}


fn print_expr(expr: &ExpressionType) {
    match expr {
        ExpressionType::LiteralExpression { value: token } => {
            if token.token_type == TokenType::Number
            || token.token_type == TokenType::String {
                print!("{}", token.literal);
            } else {
                print!("{}", token.lexeme);
            }
        }
        ExpressionType::GroupingExpression { expression } => {
            print!("(group ");
            print_expr(expression);
            print!(")");
        }
        ExpressionType::UnaryExpression { operator, right } => {
            print!("({} ", operator.lexeme);
            print_expr(right);
            print!(")");
        }
        ExpressionType::BinaryExpression { left, operator, right } => {
            print!("({} ", operator.lexeme);
            print_expr(left);
            print!(" ");
            print_expr(right);
            print!(")");
        }
    }
}

#[derive(Debug, Clone)]
enum ExpressionType {
    BinaryExpression{
        left: Box<ExpressionType>,
        operator: Token,
        right: Box<ExpressionType>
    },
    GroupingExpression{
        expression: Box<ExpressionType>
    },
    LiteralExpression{
        value: Token
    },
    UnaryExpression{
        operator: Token,
        right: Box<ExpressionType>
    }
}

