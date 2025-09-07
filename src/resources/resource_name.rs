use crate::variables::{
    StringInterpolation, VariableMap, VariableValue, values::InterpolationError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid resource name input - {}", .0.variable_type())]
    InvalidInput(VariableValue),
    #[error("Resource name data could not be interpolated to a string - {}", .0)]
    CannotInterpolate(#[from] InterpolationError),
    #[error("Didn't find a referenced variable named {}", .0)]
    VariableReferenceNotFound(String),
}

#[derive(Debug, Clone)]
pub struct ResourceName(pub String);

impl ResourceName {
    pub fn from_input(input: VariableValue, variables: &VariableMap) -> Result<Self, Error> {
        let string_val = match input {
            VariableValue::Integer(val) => val.to_string(),
            VariableValue::Float(val) => val.to_string(),
            VariableValue::Boolean(val) => val.to_string(),
            VariableValue::String(val) => val,
            VariableValue::Interpolation(val) => val.interpolate(variables)?,
            VariableValue::VariableReference(val) => match variables.get(&val) {
                Some(var) => return ResourceName::from_input(var.clone(), variables),
                None => return Err(Error::VariableReferenceNotFound(val)),
            },
            val @ _ => return Err(Error::InvalidInput(val)),
        };
        Ok(Self(string_val))
    }
}
