use crate::variables::{VariableMap, VariableValue};

pub trait TryParse {
    type Error;

    fn try_parse(value: VariableValue, variables: VariableMap);
}
