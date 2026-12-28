use logos::Logos;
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

#[derive(Logos, Debug, PartialEq)]
#[logos(error = LexingError)]
pub enum Lexer {
    #[regex(r"[ \n\t\f]+", logos::skip)]
    Ignored,

    #[token("import")]
    Import,
    #[token("enum")]
    Enum,
    #[token("fn")]
    Function,
    #[token("match")]
    Match,
    #[token("if")]
    If,
    #[token("for")]
    For,
    #[token("while")]
    While,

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

    #[regex(r"[0-9]+(u8|u16|u32|u64|i8|i16|i32|i64)?", |lex| lex.slice().to_string())]
    IntegerLiteral(String),

    #[regex("-?[0-9]+\\.[0-9]?+(u8|u16|u32|u64|i8|i16|i32|i64)?", |lex| lex.slice().parse())]
    FloatLiterals(String),

    // variable modifiers
    #[token("const")]
    Const,
    #[token("static")]
    Static,

    // values
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("null")]
    Null,

    /// any key word that was not defined and etc
    /// # Examples
    /// ```
    /// text.as_bytes.to_string();
    /// ```
    /// Will be parsed like this:
    /// ```
    /// tokens = [ Word("test"), Dot, Word("as_bytes"), LParen, RParen, Semicolon ];
    /// ```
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
    Or,
    #[token("&")]
    And,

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
    DoubleOr,
    #[token("&&")]
    DoubleAnd,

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
