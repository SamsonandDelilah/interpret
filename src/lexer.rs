//      ---lexer.rs ---

use crate::token::Token;
use std::iter::Peekable;
use std::str::Chars;

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> 
{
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
            //Arithmetic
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
                ')' => 
                {
                    self.next_char();
                    Token::RParen
                }
                '[' => 
                {
                    self.next_char();
                    Token::LBracket
                }
                ']' => 
                {
                    self.next_char();
                    Token::RBracket
                }
                '{' => 
                {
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
            // Assign
                '=' => {
                    self.next_char();
                    Token::Assign
                }
                c if c.is_digit(10) || c == '.'  => self.read_number(),
                c if c.is_alphabetic() => self.read_identifier(), 

                _ => panic!("Invalid character: {}", c),
            };  // end match
        }   // end while
        Token::Eof
    }   // end fn next_token 

    // Numbers
    fn read_number(&mut self) -> Token {
        let mut number = String::new();
        let mut has_decimal_point = false;

        while let Some(&c) = self.peek_char() {
            if c.is_digit(10) {
                number.push(self.next_char().unwrap());
            } else if c == '.' {
                if has_decimal_point {
                    // Fehler: Mehr als ein Dezimalpunkt
                    panic!("Invalid number format: multiple decimal points");
                }
                has_decimal_point = true;
                number.push(self.next_char().unwrap());
            } else {
                break;
            }
        }

        // Überprüfen, ob die Zahl mit einem Punkt endet oder nur aus einem Punkt besteht
        if number.is_empty() || number == "." || number.ends_with(".") || number.starts_with("."){
            panic!("Invalid number format: cannot be .9 or 9.");
        }

        Token::Number(number.parse().unwrap())
    }// end fn read_number
/*
    // Identifiers
    fn read_identifier(&mut self) -> Token {
        let mut ident = String::new();
        while let Some(&c) = self.peek_char() {
            if c.is_alphanumeric() {
                ident.push(self.next_char().unwrap());
            } else {
                break;
            }
        }   // end while 

        match ident.as_str() {
            "sqrt" => Token::Sqrt,
            "pow" => Token::Pow,
            _ => Token::Identifier(ident),
        }
    }   // end fn read_identifier 
*/
    /////////////////////////////////////
    // 3. Identifier-Erkennung
    /////////////////////////////////////
    fn read_identifier(&mut self) -> Token {
        let mut ident = String::new();

        // 3.1: Startzeichen muss Buchstabe oder '_' sein
        while let Some(&c) = self.peek_char() {
            // Wir erlauben alphanumerisch, '_' und \alpha-artige Namen
            if c.is_alphanumeric() || c == '_' || c == '\\' {
                ident.push(self.next_char().unwrap());
            } else {
                break;
            }
        }
        // DEBUG PRINT
        println!("DEBUG: read_identifier got '{}'", ident);
        
        // RESERVED WORDS
        if crate::token::RESERVED_KEYWORDS.contains(&ident.as_str()) {
            println!("DEBUG: '{}' is RESERVED WORD!", ident);
            return Token::ReservedWord(ident);
        }

        // 3.2: Klassifizierung
        match ident.as_str() {
            "sqr"  => Token::Sqr,
            "sqrt" => Token::Sqrt,
            "pow"  => Token::Pow,
            "sin"  => Token::Sin, 
            "cos"  => Token::Cos, 
            "tan"  => Token::Tan, 
            _ => {
                // Konstante wenn komplett UPPERCASE
                if ident.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()) {
                    Token::Constant(ident)
                }
                // Function wenn direkt '(' folgt
                else if let Some('(') = self.peek_char() {
                    Token::Function(ident)
                }
                // Standard = Identifier
                else {
                    Token::Identifier(ident)
                }
            }
        }
    }

}

