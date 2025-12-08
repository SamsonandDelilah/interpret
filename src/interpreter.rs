//      --- src/interpreter.rs ---

use crate::ast::{BinaryOp, Expr, UnaryOp, Stmt};  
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
                    
                    // ✅ VERGLEICH
                    BinaryOp::Greater => ((left_val > right_val) as i64) as f64,
                    BinaryOp::Less => ((left_val < right_val) as i64) as f64,
                    BinaryOp::Equal => ((left_val == right_val) as i64) as f64,
                    BinaryOp::NotEqual => ((left_val != right_val) as i64) as f64,
                }
            }

            Expr::Assign { name, expr } => {
                let val = self.eval(*expr);
                self.variables.insert(name, val);
                val
            }
        }
    }
    // ✅ NEU: Program evaluieren
    pub fn eval_program(&mut self, program: &[Stmt]) -> f64 {
        let mut result = 0.0;
        for stmt in program {
            result = self.eval_stmt(stmt);
        }
        result
    }

    // ✅ NEU: Single Statement evaluieren
    fn eval_stmt(&mut self, stmt: &Stmt) -> f64 {
        match stmt {
            Stmt::Expr(expr) => self.eval(expr.clone()),
            Stmt::If { condition, then_block, else_block } => {
                let cond_value = self.eval(condition.clone());
                if cond_value != 0.0 {  // truthy
                    self.eval_program(then_block)
                } else if let Some(else_block) = else_block {
                    self.eval_program(else_block)
                } else {
                    0.0
                }
            }
            Stmt::Let { name, value } => {
                let val = self.eval(value.clone());
                self.variables.insert(name.clone(), val);
                val
            }
        }
    }
}
