use std::collections::HashMap;
use thiserror::Error;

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

impl VariableValue {
    pub fn variable_type(&self) -> &'static str {
        match self {
            Self::Invalid => "Invalid",
            Self::VariableReference(_) => "VariableReference",
            Self::Integer(_) => "Integer",
            Self::Unsigned(_) => "Unsigned",
            Self::Float(_) => "Float",
            Self::Boolean(_) => "Boolean",
            Self::String(_) => "String Literal",
            Self::Interpolation(_) => "String Interpolation",
            Self::Array(_) => "Array",
            Self::Map(_) => "Map",
        }
    }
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

impl StringInterpolation {
    pub fn interpolate(&self, variables: &VariableMap) -> Result<String, InterpolationError> {
        let token_results = self
            .tokens
            .iter()
            .map(|val| match val {
                InterpolationToken::Literal(val) => Ok(val.clone()),
                InterpolationToken::Variable(val) => match variables.get(val) {
                    Some(value) => match value {
                        VariableValue::Integer(number) => Ok(number.to_string()),
                        VariableValue::Float(number) => Ok(number.to_string()),
                        VariableValue::String(val) => Ok(val.to_string()),
                        VariableValue::Interpolation(val) => val.interpolate(&variables),
                        _ => Err(InterpolationError::VariableCannotBeInterpolated(
                            val.to_string(),
                        )),
                    },
                    None => Err(InterpolationError::MissingInterpolationVariable(
                        val.to_string(),
                    )),
                },
            })
            .collect::<Result<Vec<_>, _>>();

        Ok(token_results?.join(""))
    }
}

#[derive(Debug, Clone)]
pub enum InterpolationToken {
    Literal(String),
    Variable(String),
}

#[derive(Debug, Error)]
pub enum InterpolationError {
    #[error("Missing referenced variable {}", .0)]
    MissingInterpolationVariable(String),
    #[error("Referenced variable cannot be interpolated {}", .0)]
    VariableCannotBeInterpolated(String),
}
