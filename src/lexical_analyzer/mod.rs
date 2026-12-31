mod lexer;
mod number_parser;

pub use lexer::*;
pub use number_parser::{FloatLiteral, IntLiteral};
use number_parser::{parse_float, parse_int};
