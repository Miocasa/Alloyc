use crate::lexical_analyzer::Lexer;
use crate::syntax_analyzer::ast::{BinOp, Func, Param, Program, Stmt, Type};
use logos::Span;

#[derive(Debug)]
pub enum ParseError {
    Unexpected {
        found: String,
        expected: String,
        span: Span,
    },
    UnexpectedEOF,
}

pub struct LexicalParser<'a> {
    tokens: &'a Vec<(Lexer, Span)>,
    pos: usize,
    eof: Span,
}

fn join(lhs: &Span, rhs: &Span) -> Span {
    lhs.start..rhs.end
}

const UNARY_BP: u8 = 7; // !
fn bind_op_priority(t: &Lexer) -> Option<(u8, BinOp)> {
    Some(match t {
        Lexer::DoublePipe => (1, BinOp::Or),
        Lexer::DoubleAmpersand => (2, BinOp::And),
        Lexer::DoubleEqual => (3, BinOp::Eq),
        Lexer::NotEqual => (3, BinOp::Ne),
        Lexer::Less => (4, BinOp::Lt),
        Lexer::LowerEqual => (4, BinOp::Le),
        Lexer::Greater => (4, BinOp::Gt),
        Lexer::GreaterEqual => (4, BinOp::Ge),
        Lexer::Plus => (5, BinOp::Add),
        Lexer::Minus => (5, BinOp::Sub),
        Lexer::Star => (6, BinOp::Mul),
        Lexer::Divide => (6, BinOp::Div),
        Lexer::Percent => (6, BinOp::Rem),
        _ => return None,
    })
}
impl<'a> LexicalParser<'a> {
    pub fn new(tokens: &'a Vec<(Lexer, Span)>, src_len: usize) -> Self {
        Self {
            tokens,
            pos: 0,
            eof: src_len..src_len,
        }
    }
    fn peak(&self) -> Option<&Lexer> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }
    fn peek_next(&self) -> Option<&Lexer> {
        self.tokens.get(self.pos + 1).map(|(t, _)| t)
    }

    fn is(&self, want: &Lexer) -> bool {
        self.peak() == Some(want)
    }

    fn bump(&mut self) -> Result<&'a (Lexer, Span), ParseError> {
        let item = self.tokens.get(self.pos).ok_or(ParseError::UnexpectedEOF);
        self.pos += 1;
        item
    }
    fn expect(&mut self, want: &Lexer) -> Result<&Span, ParseError> {
        if self.is(want) {
            Ok(&self.bump()?.1)
        } else {
            Err(self.unexpected(&format!("{want:?}")))
        }
    }
    fn unexpected(&self, expected: &str) -> ParseError {
        match self.tokens.get(self.pos) {
            Some((tok, span)) => ParseError::Unexpected {
                found: format!("{tok:?}"),
                expected: expected.to_string(),
                span: span.clone(),
            },
            None => ParseError::UnexpectedEOF,
        }
    }
    fn ident(&mut self) -> Result<(String, Span), ParseError> {
        // Word token to string
        match self.peak() {
            Some(Lexer::Word(_)) => match self.bump()? {
                (Lexer::Word(name), span) => Ok((name.clone(), span.clone())),
                _ => unreachable!(),
            },
            _ => Err(self.unexpected("identifier")),
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut funcs = Vec::new();
        while self.peak().is_some() {
            funcs.push(self.func()?)
        }
        Ok(Program { funcs })
    }

    ///
    /// ```txt
    /// fn do_something(a: u8, name: string) -> String {
    ///     for _ in 0..a {
    ///         println("Hello {}!", name);
    ///     }
    ///     "done".to_string()
    /// }
    /// ```
    fn func(&mut self) -> Result<Func, ParseError> {
        if self.is(&Lexer::Pub) {
            // will be added later
            self.bump()?;
        }
        let start = self.expect(&Lexer::Function)?;
        let (name, _) = self.ident()?;

        self.expect(&Lexer::LParen)?;
        let mut params = Vec::new();
        while !self.is(&Lexer::RParen) {
            let (pname, pspan) = self.ident()?;
            self.expect(&Lexer::Colon)?;
            let ty = self.ty()?;
            params.push(Param {
                name: pname,
                ty: ty,
                span: pspan,
            });

            if !self.is(&Lexer::RParen) {
                // will be added later
                self.expect(&Lexer::Comma)?;
            }
        }
        self.expect(&Lexer::RParen)?;

        let ret_ty = if self.is(&Lexer::RArrow) {
            self.bump()?;
            Some(self.ty()?)
        } else {
            None
        };

        let (body, end) = self.block()?;
        Ok(Func {
            name: name,
            params: params,
            ret: ret_ty,
            body: body,
            span: join(start, start),
        })
    }

    fn ty(&mut self) -> Result<Type, ParseError> {
        let (tok, span) = self.bump()?;
        match tok {
            Lexer::I8 => Ok(Type::I8),
            Lexer::I16 => Ok(Type::I16),
            Lexer::I32 => Ok(Type::I32),
            Lexer::I64 => Ok(Type::I64),
            Lexer::U8 => Ok(Type::U8),
            Lexer::U16 => Ok(Type::U16),
            Lexer::U32 => Ok(Type::U32),
            Lexer::U64 => Ok(Type::U64),
            Lexer::F32 => Ok(Type::F32),
            Lexer::F64 => Ok(Type::F64),
            Lexer::Char => Ok(Type::Char),
            Lexer::Str => Ok(Type::Str),
            Lexer::Bool => Ok(Type::Bool),
            Lexer::Word(name) => Ok(Type::Named(name.clone())),
            _ => Err(self.unexpected(&format!("type must be specified, find: {tok:?}"))),
        }
    }

    fn block(&self) -> Result<Vec<(Stmt, Span)>, ParseError> {
        // list of statements in {}
        let mut stmts = Vec::new();
        todo!()
    }
}
