use std::collections::HashMap;

pub type VariableArray = Vec<VariableValue>;
pub type VariableMap = HashMap<String, VariableValue>;

#[derive(Debug, Clone)]
pub enum VariableValue {
    Invalid,
    VariableReference(String),
    Integer(i64),
    Unsigned(u64),
    Float(f64),
    Boolean(bool),
    String(String),
    Interpolation(StringInterpolation),
    Array(VariableArray),
    Map(VariableMap),
}

#[derive(Debug)]
pub struct VariableDecl {
    pub name: String,
    pub value: VariableValue,
}

#[derive(Debug, Clone)]
pub struct StringInterpolation {
    pub tokens: Vec<InterpolationToken>,
}

#[derive(Debug, Clone)]
pub enum InterpolationToken {
    Literal(String),
    Variable(String),
}
