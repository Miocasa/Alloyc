use crate::args::Cli;
use crate::lexical_analyzer::{Lexer, LexingError};
use crate::syntax_analyzer::LexicalParser;
use clap::Parser;
use clap::builder::TypedValueParser;
use logos::{Logos, Span};
use std::error::Error;
use std::fs;

pub enum Token {
    Variable,
}
pub struct App {
    file_contents: String,
}
enum TokenType {
    Key,
    Operator,
    Semicolon,
    Scope,
    ArrowScope,
    RectangleScope,
}

impl App {
    pub fn new() -> App {
        Self {
            file_contents: String::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
        let args = Cli::parse();

        self.file_contents =
            fs::read_to_string(args.input).map_err(|e| format!("Source file open error: {}", e))?;

        println!("{}", self.file_contents);

        // Lexer, split string to keys
        let tokens: Vec<_> = Lexer::lexer(&self.file_contents).spanned().collect();
        // todo: collect all unparsed tokens and print detailed error

        #[cfg(debug_assertions)]
        self.print_tokens(&tokens);

        let parser = LexicalParser::new(&tokens);
        let ast = parser.parse();

        Ok(())
    }

    #[cfg(debug_assertions)]
    fn print_tokens(&self, tokens: &Vec<(Result<Lexer, LexingError>, Span)>) {
        println!("Tokens:");
        for (token, span) in tokens.iter() {
            match token {
                Ok(tok) => println!("{:?} {:?}", tok, &self.file_contents[span.clone()]),
                Err(e) => println!("Error {:?} on {:?}", e, span,),
            }
        }
    }
}
