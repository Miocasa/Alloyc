use crate::args::Cli;
use crate::lexer::Lexer;
use clap::Parser;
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

        self.file_contents = fs::read_to_string("src/main.alo")
            .map_err(|e| format!("Source file open error: {}", e,))?;

        println!("{}", self.file_contents);

        // Lexer, split string to keys
        let tokens = Lexer::new(&self.file_contents).slice_string();

        println!("Tokens:");
        for token in tokens.iter() {
            println!(
                "\"{}\",",
                &self.file_contents[token.pos..token.pos + token.len]
            );
        }

        Ok(())
    }
}
