use crate::args::Cli;
use crate::lexer::{Lexer, LexingError};
use clap::Parser;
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

        #[cfg(debug_assertions)]
        self.print_tokens(&tokens);

        Ok(())
    }
    #[cfg(debug_assertions)]
    fn print_tokens(&self, tokens: &Vec<(Result<Lexer, LexingError>, Span)>) {
        println!("Tokens:");
        for (token, span) in tokens.iter() {
            match token {
                Ok(tok) => println!("{:?} {:?}", tok, &self.file_contents[span.clone()]),
                /*Ok(tok) => {
                    let t = &self.file_contents[span.clone()];
                    print!("{} ", t);
                    if t == ";" {
                        println!()
                    }
                }*/
                Err(e) => println!(
                    "Error {:?} on {:?}",
                    e,
                    span,
                    // &self.file_contents[span.start..span.end]
                ),
            }

            // println!(
            //     "\"{}\",",
            //     &self.file_contents[token.pos..token.pos + token.len]
            // );
        }
    }
}
