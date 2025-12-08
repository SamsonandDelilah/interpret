//      --- src/main.rs ---

use interpret::{Interpreter, Parser};
use std::io::{self, Write};

fn main() {
    let mut interpreter = Interpreter::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        if input == "exit" {
            break;
        }

        // ✅ PROGRAM anstatt einzelner Expr
        let mut parser = Parser::new(input);
        let program = parser.parse_program();  // Vec<Stmt>
        let result = interpreter.eval_program(&program);  // f64
        println!("{}", result);
    }
}
