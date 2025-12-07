// Deklariere die Module für die Bibliothek
mod ast;
mod interpreter;
mod lexer;
mod parser;
mod token;

// Mache die wichtigsten Teile öffentlich verfügbar,
// damit andere Crates (wie unsere main.rs) sie benutzen können.
pub use interpreter::Interpreter;
pub use parser::Parser;