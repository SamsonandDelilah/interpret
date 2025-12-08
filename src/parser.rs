//      --- src/parser.rs ---

use crate::ast::{BinaryOp, Expr, UnaryOp, Stmt};
use crate::token::Token;
use std::iter::Peekable;
use std::str::Chars;

pub struct Parser {
    lexer: Peekable<std::vec::IntoIter<Token>>, // Annahme: Lexer liefert Vec<Token>
}

impl Parser {
    pub fn new(input: &str) -> Self {
        let mut lexer = crate::lexer::Lexer::new(input);
        let tokens = std::iter::from_fn(|| {
            let tok = lexer.next_token();
            if tok == Token::Eof { None } else { Some(tok) }
        }).collect::<Vec<_>>();
        Parser {
            lexer: tokens.into_iter().peekable(),
        }
    }

    fn next(&mut self) -> Option<Token> {
        self.lexer.next()
    }

    fn peek(&mut self) -> Option<&Token> {
        self.lexer.peek()
    }

    // Programm = Liste von Statements
    pub fn parse_program(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();

        loop {
            match self.peek() {
                Some(Token::ReservedWord(name)) if name == "if" => {
                    self.next(); // if konsumieren
                    statements.push(self.parse_if_block());
                }
                Some(Token::ReservedWord(name)) if name == "let" => {
                    self.next(); // let konsumieren
                    statements.push(self.parse_let());
                }
                Some(_) => {
                    let expr = self.parse_expression();
                    statements.push(Stmt::Expr(expr));
                }
                None => break,
            }
        }

        statements
    }

    fn parse_if_block(&mut self) -> Stmt {
        if !matches!(self.next(), Some(Token::LBrace)) {
            panic!("Expected '{{' after if");
        }

        let condition = self.parse_expression();

        let mut then_block = Vec::new();
        loop {
            // ✅ ";" überspringen
            if matches!(self.peek(), Some(Token::Semicolon)) {
                self.next(); // Semicolon konsumieren
                continue;
            }
            
            if matches!(self.peek(), Some(Token::RBrace)) {
                break; // Ende Block
            }
            
            let expr = self.parse_expression();
            then_block.push(Stmt::Expr(expr));
        }

        self.next(); // } konsumieren
        
        Stmt::If {
            condition,
            then_block,
            else_block: None,
        }
    }


    fn parse_let(&mut self) -> Stmt {
        if let Some(Token::Identifier(name)) = self.next() {
            if matches!(self.next(), Some(Token::Assign)) {
                let value = self.parse_expression();
                return Stmt::Let { name, value };
            }
        }
        panic!("Expected 'let name = value'");
    }

    // 1. ALLE Funktionen behalten + parse_comparison() HINZUFÜGEN
    fn parse_expression(&mut self) -> Expr {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Expr {
        let left = self.parse_comparison();

        if let Some(Token::Assign) = self.peek() {
            self.next(); // '=' konsumieren

            if let Expr::Variable(name) = left {
                let right = self.parse_assignment();
                return Expr::Assign {
                    name,
                    expr: Box::new(right),
                };
            } else {
                panic!("Expected variable on left side of assignment");
            }
        }
        left
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut left = self.parse_term();  // ← parse_term() NICHT power!
        
        while let Some(token) = self.lexer.peek() {
            let op = match token {
                Token::Greater => BinaryOp::Greater,
                Token::Less => BinaryOp::Less,
                Token::Equal => BinaryOp::Equal,
                Token::NotEqual => BinaryOp::NotEqual,
                _ => break,
            };
            self.lexer.next();
            let right = self.parse_term();
            left = Expr::BinaryOp { op, left: Box::new(left), right: Box::new(right) };
        }
        left
    }

    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_factor();
        
        while let Some(token) = self.lexer.peek() {
            let op = match token {
                Token::Plus => BinaryOp::Plus,
                Token::Minus => BinaryOp::Minus,
                _ => break,
            };
            self.lexer.next();
            let right = self.parse_factor();
            left = Expr::BinaryOp { op, left: Box::new(left), right: Box::new(right) };
        }
        left
    }

    fn parse_factor(&mut self) -> Expr {
        let mut left = self.parse_power();
        
        while let Some(token) = self.lexer.peek() {
            let op = match token {
                Token::Multiply => BinaryOp::Multiply,
                Token::Divide => BinaryOp::Divide,
                _ => break,
            };
            self.lexer.next();
            let right = self.parse_power();
            left = Expr::BinaryOp { op, left: Box::new(left), right: Box::new(right) };
        }
        left
    }

    fn parse_power(&mut self) -> Expr {
        let mut left = self.parse_primary();
        
        while matches!(self.lexer.peek(), Some(Token::Power)) {
            self.lexer.next();
            let right = self.parse_primary();
            left = Expr::BinaryOp {
                op: BinaryOp::Power,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        left
    }

    fn parse_primary(&mut self) -> Expr {
        if let Some(token) = self.next() {
            match token {
                Token::Number(n) => Expr::Number(n),
                Token::Identifier(name) => Expr::Variable(name),
                Token::ReservedWord(name) => Expr::Variable(name),
                Token::LParen => {
                    let expr = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')'");
                    }
                    expr
                }
                Token::Minus => {
                    let expr = self.parse_primary();
                    Expr::UnaryOp {
                        op: UnaryOp::Minus,
                        expr: Box::new(expr),
                    }
                }
                Token::Sqr => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after sqr");
                    }
                    let expr = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after sqr expression");
                    }
                    Expr::UnaryOp {
                        op: UnaryOp::Sqr,
                        expr: Box::new(expr),
                    }
                }
                Token::Sqrt => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after sqrt");
                    }
                    let expr = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after sqrt expression");
                    }
                    Expr::UnaryOp {
                        op: UnaryOp::Sqrt,
                        expr: Box::new(expr),
                    }
                }
                Token::Pow => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after pow");
                    }
                    let base = self.parse_expression();
                    if !matches!(self.next(), Some(Token::Comma)) {
                        panic!("Expected ',' between pow arguments");
                    }
                    let exponent = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after pow arguments");
                    }
                    Expr::BinaryOp {
                        op: BinaryOp::Pow,
                        left: Box::new(base),
                        right: Box::new(exponent),
                    }
                }
                Token::Sin => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after sin");
                    }
                    let arg = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after sin arguments");
                    }
                    Expr::UnaryOp {
                        op: UnaryOp::Sin,
                        expr: Box::new(arg),
                    }
                }
                Token::Cos => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after cos");
                    }
                    let arg = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after cos arguments");
                    }
                    Expr::UnaryOp {
                        op: UnaryOp::Cos,
                        expr: Box::new(arg),
                    }
                }
                Token::Tan => {
                    if !matches!(self.next(), Some(Token::LParen)) {
                        panic!("Expected '(' after tan");
                    }
                    let arg = self.parse_expression();
                    if !matches!(self.next(), Some(Token::RParen)) {
                        panic!("Expected ')' after tan arguments");
                    }
                    Expr::UnaryOp {
                        op: UnaryOp::Tan,
                        expr: Box::new(arg),
                    }
                }
                _ => panic!("Unexpected token: {:?}", token),
            }
        } else {
            panic!("Unexpected end of input");
        }
    }
}
