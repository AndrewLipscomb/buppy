use pest::Parser;
use thiserror::Error;

use crate::{
    DSLParser, Rule,
    resources::{files::parse_input::parse_file, resource_input::ResourceInput},
    variables::{VariableMap, parse_variable},
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("DSL failed to parse the input - {}", .0)]
    DslParse(Box<dyn std::error::Error>),
    #[error("No root object")]
    NoRoot,
}

#[derive(Debug, Clone)]
pub struct ParsedResources {
    pub resources: Vec<ResourceInput>,
    pub variables: VariableMap,
}

pub fn parse_input(input: &str) -> Result<ParsedResources, Error> {
    let root = DSLParser::parse(Rule::program, input)
        .map_err(|e| Error::DslParse(Box::new(e)))?
        .next()
        .ok_or_else(|| Error::NoRoot)?;

    let mut variables = VariableMap::new();

    let mut resources: Vec<ResourceInput> = vec![];

    for inner in root.into_inner() {
        match inner.as_rule() {
            Rule::variable_decl => {
                let variable = parse_variable(inner);
                variables.insert(variable.name, variable.value);
            }
            Rule::file_decl => resources.push(ResourceInput::File(parse_file(inner))),
            Rule::EOI => {}
            _ => {
                dbg!(inner);
            }
        }
    }

    Ok(ParsedResources {
        resources,
        variables,
    })
}
