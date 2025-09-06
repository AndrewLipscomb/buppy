use pest::iterators::Pair;

use crate::{
    Rule,
    variables::{VariableValue, handle_unexpected_parse_case, parse_variable_value},
};

#[derive(Debug)]
pub struct FileInput {
    ensure: Option<VariableValue>,
    filename: Option<VariableValue>,
    owner: Option<VariableValue>,
    group: Option<VariableValue>,
    mode: Option<VariableValue>,
}

fn parse_file<'a>(pair: Pair<'a, Rule>) -> FileInput {
    let mut ensure = None;
    let mut filename = None;
    let mut owner = None;
    let mut group = None;
    let mut mode = None;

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

    FileInput {
        ensure,
        filename,
        owner,
        group,
        mode,
    }
}
