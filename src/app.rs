use crate::args::Cli;
use crate::lexical_analyzer::Lexer;
use crate::syntax_analyzer::{LexicalParser, Program};
use clap::Parser as ClapParser;
use logos::{Logos, Span};
use std::error::Error;
use std::fs;

pub struct App {
    file_contents: String,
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
        let mut tokens = Vec::new();

        for (tok, span) in Lexer::lexer(&self.file_contents).spanned() {
            match tok {
                Ok(Lexer::InlineComment(_)) => {
                    if args.include_comments {
                        tokens.push((tok.unwrap(), span))
                    }
                }
                Ok(t) => tokens.push((t, span)),
                Err(e) => return Err(format!("lexing error {e:?} at {span:?}").into()),
            }
        }

        if args.debug_print_tokens {
            self.print_tokens(&tokens);
        }

        let ast: Program = LexicalParser::new(&tokens, self.file_contents.len())
            .parse_program()
            .map_err(|e| format!("parse error: {e:?}"))?;

        println!("{:?}", ast);
        Ok(())
    }

    fn print_tokens(&self, tokens: &Vec<(Lexer, Span)>) {
        println!("found tokens: {{");
        for (tok, span) in tokens.iter() {
            println!("\t {:?} {:?}", tok, &self.file_contents[span.clone()])
        }
        println!("}}");
    }
}
