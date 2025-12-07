use interpret::{Interpreter, Parser}; // Benutze die Funktionalität aus deiner Lib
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

        // Der restliche Code bleibt gleich
        let mut parser = Parser::new(input);
        let ast = parser.parse();
        let result = interpreter.eval(ast);
        println!("{}", result);
    }
}