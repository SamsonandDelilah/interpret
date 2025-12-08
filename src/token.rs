//      --- src/tokens.rs ---

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Numbers
    Number(f64),    // IEEE 754 Standard (binary64)
    
    // Arithmetic operators
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,          // as ^ Operator



    // Mathematical functions
    Sqr,            // as identifier x^2
    Sqrt,           // as identifier root(2)
    Pow,            // as function identifier pow(2,3)

    Sin,
    Cos,
    Tan,

    // Grouping symbols
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,

    Greater,
    Less,
    GreaterEq,
    LessEq,
    Equal,
    NotEqual,
    
    // Separators
    Comma,      // ,     
    Semicolon,  // ;
    Dot,        // .
    Colon,      // :

    // Identifiers
    Identifier(String),     // z.B. variable_name
    ReservedWord(String),
    Function(String),       // z.B. my_function
    Constant(String),       // z.B. MY_CONSTANT

    // Assign
    Assign,
    Eof,

}

pub const RESERVED_KEYWORDS: &[&str] = &[
    "if", "else", "while", "fn", "let", "return", "true", "false"
];