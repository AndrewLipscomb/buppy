use crate::variables::{VariableMap, VariableValue};
use thiserror::Error;

pub trait ParseVariable: Sized {
    type Error;

    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error>;
}

#[derive(Debug, Error)]
pub enum PrimitiveParseError {
    #[error("Incorrect variable type {}", .0)]
    IncorrectVariableType(&'static str),
    #[error("A variable with name '{}' was not found", .0)]
    ReferenceVariableNotFound(String),
    #[error("Inner error {}", .0)]
    Inner(Box<dyn std::error::Error>),
}

impl ParseVariable for String {
    type Error = PrimitiveParseError;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        match value {
            VariableValue::VariableReference(inner) => variables
                .get(&inner)
                .map(|val| Self::parse_variable(val.clone(), variables))
                .ok_or_else(|| PrimitiveParseError::ReferenceVariableNotFound(inner))?,
            VariableValue::String(val) => Ok(val),
            VariableValue::Interpolation(val) => val
                .interpolate(variables)
                .map_err(|e| PrimitiveParseError::Inner(Box::new(e))),
            val @ _ => Err(PrimitiveParseError::IncorrectVariableType(
                val.variable_type(),
            )),
        }
    }
}

impl ParseVariable for bool {
    type Error = PrimitiveParseError;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        match value {
            VariableValue::VariableReference(inner) => variables
                .get(&inner)
                .map(|val| Self::parse_variable(val.clone(), variables))
                .ok_or_else(|| PrimitiveParseError::ReferenceVariableNotFound(inner))?,
            VariableValue::Boolean(val) => Ok(val),
            val @ _ => Err(PrimitiveParseError::IncorrectVariableType(
                val.variable_type(),
            )),
        }
    }
}

impl ParseVariable for u64 {
    type Error = PrimitiveParseError;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        match value {
            VariableValue::VariableReference(inner) => variables
                .get(&inner)
                .map(|val| Self::parse_variable(val.clone(), variables))
                .ok_or_else(|| PrimitiveParseError::ReferenceVariableNotFound(inner))?,
            VariableValue::Unsigned(val) => Ok(val),
            val @ _ => Err(PrimitiveParseError::IncorrectVariableType(
                val.variable_type(),
            )),
        }
    }
}

impl ParseVariable for i64 {
    type Error = PrimitiveParseError;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        match value {
            VariableValue::VariableReference(inner) => variables
                .get(&inner)
                .map(|val| Self::parse_variable(val.clone(), variables))
                .ok_or_else(|| PrimitiveParseError::ReferenceVariableNotFound(inner))?,
            VariableValue::Integer(val) => Ok(val),
            VariableValue::Unsigned(val) => Ok(val as i64),
            val @ _ => Err(PrimitiveParseError::IncorrectVariableType(
                val.variable_type(),
            )),
        }
    }
}

impl ParseVariable for f64 {
    type Error = PrimitiveParseError;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        match value {
            VariableValue::VariableReference(inner) => variables
                .get(&inner)
                .map(|val| Self::parse_variable(val.clone(), variables))
                .ok_or_else(|| PrimitiveParseError::ReferenceVariableNotFound(inner))?,
            VariableValue::Float(val) => Ok(val),
            VariableValue::Integer(val) => Ok(val as f64),
            VariableValue::Unsigned(val) => Ok(val as f64),
            val @ _ => Err(PrimitiveParseError::IncorrectVariableType(
                val.variable_type(),
            )),
        }
    }
}
