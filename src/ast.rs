//          --- src/ast.rs ---

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Variable(String),
    UnaryOp {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    BinaryOp {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Assign {
        name: String,
        expr: Box<Expr>,
    },
}

// Statements für if/let/while
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expr(Expr),                    // 1 + 2
    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
    },
    Let {
        name: String,
        value: Expr,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Minus,
    Sqr,
    Sqrt,
    Sin,
    Cos,
    Tan,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
    Pow,
    Greater,     // >
    Less,        // <
    Equal,       // ==
    NotEqual,    // !=
}