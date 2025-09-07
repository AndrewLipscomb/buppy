pub mod parse_input;
pub mod parse_resource;
pub mod parse_variable;
pub mod parsing;
pub mod values;

pub use parse_variable::ParseVariable;
pub use parsing::{handle_unexpected_parse_case, parse_variable, parse_variable_value};
pub use values::{
    InterpolationToken, StringInterpolation, VariableArray, VariableDecl, VariableMap,
    VariableValue,
};
