//      ---lexer.rs ---

use crate::token::Token;
use std::iter::Peekable;
use std::str::Chars;

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input: input.chars().peekable(),
        }
    }

    fn next_char(&mut self) -> Option<char> {
        self.input.next()
    }

    fn peek_char(&mut self) -> Option<&char> {
        self.input.peek()
    }
    
    pub fn next_token(&mut self) -> Token {
        while let Some(&c) = self.peek_char() {
            if c.is_whitespace() {
                self.next_char();
                continue;
            }

            return match c {
                // Arithmetic
                '+' => {
                    self.next_char();
                    Token::Plus
                }
                '-' => {
                    self.next_char();
                    Token::Minus
                }
                '*' => {
                    self.next_char();
                    Token::Multiply
                }
                '/' => {
                    self.next_char();
                    Token::Divide
                }
                '^' => {
                    self.next_char();
                    Token::Power
                }

                // Grouping symbols     
                '(' => {
                    self.next_char();
                    Token::LParen
                }
                ')' => {
                    self.next_char();
                    Token::RParen
                }
                '[' => {
                    self.next_char();
                    Token::LBracket
                }
                ']' => {
                    self.next_char();
                    Token::RBracket
                }
                '{' => {
                    self.next_char();
                    Token::LBrace
                }
                '}' => {
                    self.next_char();
                    Token::RBrace
                }
                // Separators     
                ',' => {
                    self.next_char();
                    Token::Comma
                }      
                ';' => {
                    self.next_char();
                    Token::Semicolon
                }    
                '.' => {
                    self.next_char();
                    Token::Dot
                }    
                ':' => {
                    self.next_char();
                    Token::Colon
                }              
                // ✅ VERGLEICH + ASSIGN
                '=' => {
                    self.next_char();
                    if let Some(&next_c) = self.peek_char() {
                        if next_c == '=' {
                            self.next_char();
                            Token::Equal
                        } else {
                            Token::Assign
                        }
                    } else {
                        Token::Assign
                    }
                }
                '!' => {
                    self.next_char();
                    if let Some(&next_c) = self.peek_char() {
                        if next_c == '=' {
                            self.next_char();
                            Token::NotEqual
                        } else {
                            panic!("Invalid character after !: {}", next_c);
                        }
                    } else {
                        panic!("Expected = after !");
                    }
                }
                '>' => {
                    self.next_char();
                    Token::Greater
                }
                '<' => {
                    self.next_char();
                    Token::Less
                }

                // Numbers
                c if c.is_digit(10) || c == '.' => self.read_number(),
                
                // Identifiers
                c if c.is_alphabetic() => self.read_identifier(),
                
                _ => panic!("Invalid character: {}", c),
            };  // ← Klammer schließen!
        }
        Token::Eof
    }

    // Numbers
    fn read_number(&mut self) -> Token {
        let mut number = String::new();
        let mut has_decimal_point = false;

        while let Some(&c) = self.peek_char() {
            if c.is_digit(10) {
                number.push(self.next_char().unwrap());
            } else if c == '.' {
                if has_decimal_point {
                    panic!("Invalid number format: multiple decimal points");
                }
                has_decimal_point = true;
                number.push(self.next_char().unwrap());
            } else {
                break;
            }
        }

        if number.is_empty() || number == "." || number.ends_with(".") || number.starts_with("."){
            panic!("Invalid number format: cannot be .9 or 9.");
        }

        Token::Number(number.parse().unwrap())
    }

    // Identifiers + Reserved Words
    fn read_identifier(&mut self) -> Token {
        let mut ident = String::new();

        while let Some(&c) = self.peek_char() {
            if c.is_alphanumeric() || c == '_' || c == '\\' {
                ident.push(self.next_char().unwrap());
            } else {
                break;
            }
        }
        
        println!("DEBUG: read_identifier got '{}'", ident);
        
        // RESERVED WORDS
        if crate::token::RESERVED_KEYWORDS.contains(&ident.as_str()) {
            println!("DEBUG: '{}' is RESERVED WORD!", ident);
            return Token::ReservedWord(ident);
        }

        // Mathematical functions
        match ident.as_str() {
            "sqr"  => return Token::Sqr,
            "sqrt" => return Token::Sqrt,
            "pow"  => return Token::Pow,
            "sin"  => return Token::Sin, 
            "cos"  => return Token::Cos, 
            "tan"  => return Token::Tan, 
            _ => {}
        }

        // Constant wenn UPPERCASE
        if ident.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()) {
            Token::Constant(ident)
        }
        // Function wenn ( folgt
        else if let Some('(') = self.peek_char() {
            Token::Function(ident)
        }
        // Standard Identifier
        else {
            Token::Identifier(ident)
        }
    }
}
