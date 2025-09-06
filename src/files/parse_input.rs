use pest::iterators::Pair;

use crate::{
    Rule,
    variables::{VariableValue, handle_unexpected_parse_case, parse_variable_value},
};

#[derive(Debug)]
pub struct FileParseInput {
    pub ensure: Option<VariableValue>,
    pub filename: Option<VariableValue>,
    pub owner: Option<VariableValue>,
    pub group: Option<VariableValue>,
    pub mode: Option<VariableValue>,
    pub content: Option<VariableValue>,
}

fn parse_file<'a>(pair: Pair<'a, Rule>) -> FileParseInput {
    let mut ensure = None;
    let mut filename = None;
    let mut owner = None;
    let mut group = None;
    let mut mode = None;
    let mut content = None;

    for inner in pair.into_inner() {
        match inner.as_rule() {
            Rule::filename => {
                filename = Some(VariableValue::VariableReference(
                    inner.as_str().trim().to_string(),
                ))
            }
            Rule::file_body => {
                for inner in inner.into_inner() {
                    match inner.as_rule() {
                        Rule::ensure => {
                            ensure = parse_variable_value(inner.into_inner().next().unwrap()).into()
                        }
                        Rule::file_prop => {
                            for inner in inner.into_inner() {
                                match inner.as_rule() {
                                    Rule::owner => {
                                        owner =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                                .into()
                                    }
                                    Rule::group => {
                                        group =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                                .into()
                                    }
                                    Rule::mode => {
                                        mode =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                                .into()
                                    }
                                    Rule::content => {
                                        content =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                                .into()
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
            }
            _ => {
                handle_unexpected_parse_case(inner);
            }
        }
    }

    FileParseInput {
        ensure,
        filename,
        owner,
        group,
        mode,
        content,
    }
}
