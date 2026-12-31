use crate::lexical_analyzer::LexingError;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
pub enum IntType {
    None,
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct IntLiteral {
    pub value: String,
    pub ty: Option<IntType>,
}

pub fn parse_int(s: &str) -> Result<IntLiteral, LexingError> {
    let split = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let (digits, suffix) = s.split_at(split);

    let value = digits;
    let ty = match suffix {
        "" => Some(IntType::None),
        "i8" => Some(IntType::I8),
        "i16" => Some(IntType::I16),
        "i32" => Some(IntType::I32),
        "i64" => Some(IntType::I64),
        "u8" => Some(IntType::U8),
        "u16" => Some(IntType::U16),
        "u32" => Some(IntType::U32),
        "u64" => Some(IntType::U64),
        _ => return Err(LexingError::Other),
    };

    Ok(IntLiteral {
        value: value.to_string(),
        ty,
    })
}

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
pub enum FloatType {
    None,
    F32,
    F64,
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct FloatLiteral {
    pub value: f64,
    pub ty: Option<FloatType>,
}

pub fn parse_float(s: &str) -> Result<FloatLiteral, LexingError> {
    let split = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let (digits, suffix) = s.split_at(split);

    let value = digits.parse::<f64>()?;

    let ty = match suffix {
        "" => Some(FloatType::None),
        "f32" => Some(FloatType::F32),
        "f64" => Some(FloatType::F64),
        _ => return Err(LexingError::Other),
    };

    Ok(FloatLiteral { value, ty })
}
