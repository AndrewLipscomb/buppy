use crate::{
    resources::files::error::Error,
    variables::{ParseVariable, VariableMap, VariableValue},
};

#[derive(Debug)]
pub enum FileEnsure {
    Present,
    Absent,
}

impl ParseVariable for FileEnsure {
    type Error = Error;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        let string_value =
            String::parse_variable(value, variables).map_err(|e| Error::InnerError(Box::new(e)))?;

        match string_value.as_str() {
            "present" => Ok(FileEnsure::Present),
            "absent" => Ok(FileEnsure::Absent),
            _ => Err(Error::ParseEnsure(string_value)),
        }
    }
}
