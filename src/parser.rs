//      --- src/parser.rs ---

use crate::ast::{BinaryOp, Expr, UnaryOp};
use crate::lexer::Lexer;
use crate::token::Token;
use std::iter::Peekable;

pub struct Parser<'a> {
    lexer: Peekable<LexerIter<'a>>,
}

struct LexerIter<'a> {
    lexer: Lexer<'a>,
}

impl<'a> Iterator for LexerIter<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        match self.lexer.next_token() {
            Token::Eof => None,
            token => Some(token),
        }
    }
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Parser {
            lexer: LexerIter {
                lexer: Lexer::new(input),
            }
            .peekable(),
        }
    }

    pub fn parse(&mut self) -> Expr {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Expr {
        let left = self.parse_expression();

        if let Some(Token::Assign) = self.lexer.peek() {
            self.lexer.next(); // consume '='
            if let Expr::Variable(name) = left {
                let right = self.parse_assignment();
                return Expr::Assign {
                    name,
                    expr: Box::new(right),
                };
            } else {
                panic!("Expected variable name before '='");
            }
        }

        left
    }

    fn parse_expression(&mut self) -> Expr {
        self.parse_term()
    }

    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_factor();

        while let Some(token) = self.lexer.peek() {
            let op = match token {
                Token::Plus => BinaryOp::Plus,
                Token::Minus => BinaryOp::Minus,
                _ => break,
            };

            self.lexer.next(); // consume operator
            let right = self.parse_factor();
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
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

            self.lexer.next(); // consume operator
            let right = self.parse_power();
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        left
    }

    fn parse_power(&mut self) -> Expr {
        let mut left = self.parse_primary();

        while let Some(Token::Power) = self.lexer.peek() {
            self.lexer.next(); // consume '^'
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
        if let Some(token) = self.lexer.next() {
            match token {
                Token::Number(n) => Expr::Number(n),
                Token::Identifier(name) => Expr::Variable(name),
                Token::ReservedWord(name) => Expr::Variable(name),
                Token::LParen => {
                    let expr = self.parse_expression();
                    if let Some(Token::RParen) = self.lexer.next() {
                        expr
                    } else {
                        panic!("Expected ')'");
                    }
                }
                Token::Minus => {
                    let expr = self.parse_primary();
                    Expr::UnaryOp {
                        op: UnaryOp::Minus,
                        expr: Box::new(expr),
                    }
                }
                Token::Sqr => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let expr = self.parse_expression();
                        if let Some(Token::RParen) = self.lexer.next() {
                            Expr::UnaryOp {
                                op: UnaryOp::Sqr,
                                expr: Box::new(expr),
                            }
                        } else {
                            panic!("Expected ')' after sqr expression");
                        }
                    } else {
                        panic!("Expected '(' after sqr");
                    }
                }                
                Token::Sqrt => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let expr = self.parse_expression();
                        if let Some(Token::RParen) = self.lexer.next() {
                            Expr::UnaryOp {
                                op: UnaryOp::Sqrt,
                                expr: Box::new(expr),
                            }
                        } else {
                            panic!("Expected ')' after sqrt expression");
                        }
                    } else {
                        panic!("Expected '(' after sqrt");
                    }
                }

                Token::Pow => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let base = self.parse_expression(); // Erstes Argument (Basis)
                        
                        if let Some(Token::Comma) = self.lexer.next() {
                            let exponent = self.parse_expression(); // Zweites Argument (Exponent)
                            
                            if let Some(Token::RParen) = self.lexer.next() {
                                Expr::BinaryOp {
                                    op: BinaryOp::Pow,
                                    left: Box::new(base),
                                    right: Box::new(exponent),
                                }
                            } else {
                                panic!("Expected ')' after pow arguments");
                            }
                        } else {
                            panic!("Expected ',' between pow arguments");
                        }
                    } else {
                        panic!("Expected '(' after pow");
                    }
                }
                Token::Sin => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let base = self.parse_expression(); // Erstes Argument (Basis)

                            if let Some(Token::RParen) = self.lexer.next() {
                                Expr::UnaryOp {
                                    op: UnaryOp::Sin,
                                    expr: Box::new(base),
                                }
                            } else {
                                panic!("Expected ')' after sin arguments");
                            }
                    } else {
                        panic!("Expected '(' after sin");
                    }
                }
                Token::Cos => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let base = self.parse_expression(); // Erstes Argument (Basis)

                            if let Some(Token::RParen) = self.lexer.next() {
                                Expr::UnaryOp {
                                    op: UnaryOp::Cos,
                                    expr: Box::new(base),
                                }
                            } else {
                                panic!("Expected ')' after cos arguments");
                            }
                    } else {
                        panic!("Expected '(' after cos");
                    }
                }
                Token::Tan => {
                    if let Some(Token::LParen) = self.lexer.next() {
                        let base = self.parse_expression(); // Erstes Argument (Basis)

                            if let Some(Token::RParen) = self.lexer.next() {
                                Expr::UnaryOp {
                                    op: UnaryOp::Tan,
                                    expr: Box::new(base),
                                }
                            } else {
                                panic!("Expected ')' after tan arguments");
                            }
                    } else {
                        panic!("Expected '(' after tan");
                    }
                }
                Token::ReservedWord(name) => Expr::Variable(name),
                _ => panic!("Unexpected token: {:?}", token),
            }
        } else {
            panic!("Unexpected end of input");
        }
    }
}


#[cfg(test)]
mod parser_complex_tests {
    use super::*;
    use crate::ast::{Expr, BinaryOp, UnaryOp};

    fn parse_expr(input: &str) -> Expr {
        let mut parser = Parser::new(input);
        parser.parse()
    }

    #[test]
    fn test_operator_precedence() {
        // Ausdruck: 3 + 4 * 2 ^ 3
        let ast = parse_expr("3 + 4 * 2 ^ 3");

        // Erwartet: 3 + (4 * (2 ^ 3))
        if let Expr::BinaryOp { op, left, right } = &ast {
            assert_eq!(*op, BinaryOp::Plus);
            if let Expr::Number(n) = **left {
                assert_eq!(n, 3.0);
            } else {
                panic!("Left side should be number 3");
            }
            if let Expr::BinaryOp { op: op_mul, left: left_mul, right: right_mul } = &**right {
                assert_eq!(*op_mul, BinaryOp::Multiply);
                if let Expr::Number(n_mul) = **left_mul {
                    assert_eq!(n_mul, 4.0);
                } else {
                    panic!("Left multiply should be number 4");
                }
                if let Expr::BinaryOp { op: op_pow, left: left_pow, right: right_pow } = &**right_mul {
                    assert_eq!(*op_pow, BinaryOp::Power);
                    if let Expr::Number(n_pow) = **left_pow {
                        assert_eq!(n_pow, 2.0);
                    }
                    if let Expr::Number(n_exp) = **right_pow {
                        assert_eq!(n_exp, 3.0);
                    }
                } else {
                    panic!("Right multiply should be power expression");
                }
            } else {
                panic!("Right side should be multiply");
            }
        } else {
            panic!("Expected top-level plus expression");
        }
    }

    #[test]
    fn test_parentheses_override_precedence() {
        // Ausdruck: (3 + 4) * 5
        let ast = parse_expr("(3 + 4) * 5");

        if let Expr::BinaryOp { op, left, right } = &ast {
            assert_eq!(*op, BinaryOp::Multiply);
            if let Expr::BinaryOp { op: op_plus, left: left_plus, right: right_plus } = &**left {
                assert_eq!(*op_plus, BinaryOp::Plus);
                if let Expr::Number(n) = **left_plus {
                    assert_eq!(n, 3.0);
                }
                if let Expr::Number(n) = **right_plus {
                    assert_eq!(n, 4.0);
                }
            } else {
                panic!("Left side should be plus expression");
            }
            if let Expr::Number(n) = **right {
                assert_eq!(n, 5.0);
            } else {
                panic!("Right side should be number 5");
            }
        } else {
            panic!("Expected top-level multiply expression");
        }
    }

    #[test]
    fn test_unary_minus_and_assignment() {
        // Ausdruck: x = - (2 + 3)
        let ast = parse_expr("x = -(2 + 3)");

        if let Expr::Assign { name, expr } = &ast {
            assert_eq!(name, "x");
            if let Expr::UnaryOp { op, expr: unary_expr } = &**expr {
                assert_eq!(*op, UnaryOp::Minus);
                if let Expr::BinaryOp { op: op_plus, left, right } = &**unary_expr {
                    assert_eq!(*op_plus, BinaryOp::Plus);
                    if let Expr::Number(n) = **left {
                        assert_eq!(n, 2.0);
                    }
                    if let Expr::Number(n) = **right {
                        assert_eq!(n, 3.0);
                    }
                } else {
                    panic!("Unary expression should contain plus expression");
                }
            } else {
                panic!("Right side of assignment should be unary minus");
            }
        } else {
            panic!("Expected assignment expression");
        }
    }
}
