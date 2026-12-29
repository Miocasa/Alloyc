use crate::lexical_analyzer::{IntType, Lexer, LexingError};
use logos::Span as LogSpan;
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct LexicalParser<'a> {
    tokens: &'a Vec<(Result<Lexer, LexingError>, LogSpan)>,
}

#[derive(Debug, Clone, Copy)]
pub struct Tree;
impl<'a> LexicalParser<'a> {
    pub fn new(tokens: &'a Vec<(Result<Lexer, LexingError>, LogSpan)>) -> Self {
        Self { tokens }
    }
    pub fn parse(&self) -> Tree {
        todo!()
    }
}
