use pest::iterators::Pair;

use crate::{
    Rule,
    resources::{
        files::{ensure::FileEnsure, error::Error, file::FileDesiredState},
        resource_name::ResourceName,
    },
    variables::{
        ParseVariable, VariableMap, VariableValue, handle_unexpected_parse_case,
        parse_resource::ParseResource, parse_variable_value,
    },
};

#[derive(Debug, Clone)]
pub struct FileParseInput {
    pub name: VariableValue,
    pub ensure: Option<VariableValue>,
    pub owner: Option<VariableValue>,
    pub group: Option<VariableValue>,
    pub mode: Option<VariableValue>,
    pub content: Option<VariableValue>,
    pub path: Option<VariableValue>,
}

pub fn parse_file<'a>(pair: Pair<'a, Rule>) -> FileParseInput {
    assert_eq!(pair.as_rule(), Rule::file_decl);

    let mut pairs = pair.into_inner().into_iter();
    let name = parse_variable_value(pairs.next().expect("DSL missing resource name"));

    let mut ensure = None;
    let mut owner = None;
    let mut group = None;
    let mut mode = None;
    let mut content = None;
    let mut path = None;

    let body_pair = pairs.next().expect("DSL missing resource body");
    for inner in body_pair.into_inner() {
        match inner.as_rule() {
            Rule::ensure => {
                ensure = parse_variable_value(inner.into_inner().next().unwrap()).into()
            }
            Rule::file_prop => {
                for inner in inner.into_inner() {
                    match inner.as_rule() {
                        Rule::owner => {
                            owner = parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        Rule::group => {
                            group = parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        Rule::mode => {
                            mode = parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        Rule::content => {
                            content =
                                parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        Rule::path => {
                            path = parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        _ => {
                            handle_unexpected_parse_case(inner);
                        }
                    }
                }
            }
            _ => {
                handle_unexpected_parse_case(inner);
            }
        }
    }

    FileParseInput {
        name,
        ensure,
        owner,
        group,
        mode,
        content,
        path,
    }
}

impl ParseResource for FileParseInput {
    type Output = FileDesiredState;
    type Error = Error;

    fn parse_resource(self, variables: &VariableMap) -> Result<Self::Output, Self::Error> {
        let FileParseInput {
            name,
            ensure,
            owner,
            group,
            mode,
            content,
            path,
        } = self;

        let name = ResourceName::from_input(name, variables)?;

        let content = content
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "".into());

        let ensure = ensure
            .map(|val| {
                FileEnsure::parse_variable(val, variables)
                    .map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| FileEnsure::Absent);

        let path = path
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| name.0.clone());

        let owner = owner
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "root".into());

        let group = group
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "root".into());

        let mode = mode
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "0664".into());

        Ok(FileDesiredState {
            ensure,
            owner,
            group,
            mode,
            content,
            path,
        })
    }
}
