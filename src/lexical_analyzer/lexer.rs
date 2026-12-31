use crate::lexical_analyzer::{FloatLiteral, IntLiteral, parse_float, parse_int};
use logos::Logos;
use serde::{Deserialize, Serialize};
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, PartialEq, Clone, Default)]
pub enum LexingError {
    NumberParseError,
    ParseIntError,
    ParseFloatError,
    ParseCharError,
    ParseStringError,
    #[default]
    Other,
}

impl From<ParseIntError> for LexingError {
    fn from(_: ParseIntError) -> Self {
        LexingError::ParseIntError
    }
}

impl From<ParseFloatError> for LexingError {
    fn from(_: ParseFloatError) -> Self {
        LexingError::ParseFloatError
    }
}
impl From<!> for LexingError {
    fn from(_: !) -> Self {
        LexingError::Other
    }
}

#[derive(Logos, Debug, PartialEq, Clone, Serialize, Deserialize)]
#[logos(error = LexingError)]
pub enum Lexer {
    #[regex(r"[ \n\t\f]+", logos::skip)]
    Ignored,

    // basic functional
    #[token("import")]
    Import,
    #[token("let")] // key word to declare variable
    Let,
    #[token("enum")]
    Enum,
    #[token("fn")]
    Function,
    #[token("match")]
    Match,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("return")]
    Return,

    // cycles
    #[token("for")]
    For,
    #[token("in")]
    In,
    #[token("..")]
    DotDot,
    #[token("while")]
    While,

    // OOP
    #[token("impl")]
    Impl,
    #[token("trait")] // rust like trait syntax
    Trait,

    // public modifier
    #[token("pub")]
    Pub,

    // symbols
    #[token(".")]
    Dot,
    #[token("::")]
    PathSep,
    #[token(":")]
    Colon,

    #[token("->")]
    RArrow,
    #[token("<-")]
    LArrow,
    #[token("=>")]
    FatArrow,

    #[token(";")]
    Semicolon,
    #[token(",")]
    Comma,

    // variables
    #[regex(r#""[^"]*""#, |lex| lex.slice().to_string())]
    String(String),

    #[regex(r"[0-9]+(u8|u16|u32|u64|i8|i16|i32|i64)?", |lex| parse_int(lex.slice()))]
    Integer(IntLiteral),

    #[regex(r"[0-9]+\.[0-9]+(f32|f64)?|[0-9]+(f32|f64)", |lex| parse_float(lex.slice()))]
    Float(FloatLiteral),

    // variable modifiers
    #[token("const")]
    Const,
    #[token("static")]
    Static,
    #[token("unsigned")]
    Unsigned,
    #[token("constexpr")]
    Constexpr,

    // basic types, numbers will be imported from "stdint.h"
    #[token("i8")]
    I8,
    #[token("i16")]
    I16,
    #[token("i32")]
    I32,
    #[token("i64")]
    I64,

    #[token("u8")]
    U8,
    #[token("u16")]
    U16,
    #[token("u32")]
    U32,
    #[token("u64")]
    U64,

    #[token("f32")]
    F32, // float
    #[token("f64")]
    F64, // double

    #[token("char")]
    Char,
    #[token("str")]
    Str,

    #[token("bool")]
    Bool,

    // values
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("null")]
    Null,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().parse())]
    Word(String),

    // Delimiters
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,

    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,

    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,

    // Logical operators
    #[token("=")]
    Equal,
    #[token("!=")]
    NotEqual,
    #[token("|")]
    Pipe,
    #[token("&")]
    Ampersand,

    #[token("!")]
    Bang,

    #[token("~")]
    Tilde,

    #[token(">=")]
    GreaterEqual,
    #[token("<=")]
    LowerEqual,

    #[token("==")]
    DoubleEqual,
    #[token("||")]
    DoublePipe,
    #[token("&&")]
    DoubleAmpersand,

    #[token("<<")]
    DoubleLess,
    #[token(">>")]
    DoubleGreater,

    #[token("<")]
    Less,
    #[token(">")]
    Greater,

    #[token("&=")]
    AndEqual,
    #[token("|=")]
    OrEqual,

    // Comments
    #[regex(r"//[^\n]*", |lex| lex.slice().parse(), allow_greedy = true)]
    InlineComment(String),

    #[token("/*")]
    OpenComBlock,
    #[token("*/")]
    CloseComBlock,

    // Mathematical
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("+=")]
    EqualPlus,
    #[token("-=")]
    EqualMinus,

    #[token("*")]
    Star,
    #[token("/")]
    Divide,
    #[token("%")]
    Percent,

    #[token("*=")]
    EqualStar,
    #[token("/=")]
    EqualDivide,
    #[token("%=")]
    EqualPercent,
    #[token("^")]
    Caret,
}
