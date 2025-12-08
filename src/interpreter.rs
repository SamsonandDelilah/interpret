//      --- src/interpreter.rs ---
use crate::ast::{BinaryOp, Expr, UnaryOp};
use crate::token::RESERVED_KEYWORDS;
use std::collections::HashMap;

pub struct Interpreter {
    variables: HashMap<String, f64>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            variables: HashMap::new(),
        }
    }

    pub fn eval(&mut self, expr: Expr) -> f64 {
        match expr {
            Expr::Number(n) => n,
            Expr::Variable(name) if RESERVED_KEYWORDS.contains(&name.as_str()) => 0.0,
            Expr::Variable(name) => self.variables.get(&name).copied().unwrap_or(0.0),
            Expr::UnaryOp { op, expr } => {
                let val = self.eval(*expr);
                match op {
                    UnaryOp::Minus => -val,
                    UnaryOp::Sqr => val.powf(2.0),
                    UnaryOp::Sqrt => val.sqrt(),
                    UnaryOp::Sin => val.to_radians().sin(),
                    UnaryOp::Cos => val.to_radians().cos(),
                    UnaryOp::Tan => val.to_radians().tan(),
                }
            }
            Expr::BinaryOp { op, left, right } => {
                let left_val = self.eval(*left);
                let right_val = self.eval(*right);
                match op {
                    BinaryOp::Plus => left_val + right_val,
                    BinaryOp::Minus => left_val - right_val,
                    BinaryOp::Multiply => left_val * right_val,
                    BinaryOp::Divide => left_val / right_val,
                    BinaryOp::Power | BinaryOp::Pow => left_val.powf(right_val),
                }
            }
            Expr::Assign { name, expr } => {
                let val = self.eval(*expr);
                self.variables.insert(name, val);
                val
            }
        }
    }
}
