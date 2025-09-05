#![allow(dead_code)]

mod variables;

use pest::{Parser, iterators::Pair};
use pest_derive::Parser;

use crate::variables::{VariableMap, VariableValue, parse_variable_value};

#[derive(Parser)]
#[grammar = "dsl.pest"] // grammar file included below
struct DSLParser;

#[derive(Debug)]
enum Type {
    File,
}

#[derive(Debug)]
struct FileDesc {
    typ: Type,
    ensure: Option<VariableValue>,
    filename: Option<VariableValue>,
    owner: Option<VariableValue>,
    group: Option<VariableValue>,
    mode: Option<VariableValue>,
}

#[derive(Debug)]
pub struct VariableDecl {
    pub name: String,
    pub value: VariableValue,
}

fn parse_variable<'a>(pair: Pair<'a, Rule>) -> VariableDecl {
    let mut name = String::new();
    let mut value = VariableValue::Invalid;
    for inner in pair.into_inner() {
        match inner.as_rule() {
            Rule::variable => name = inner.as_str().trim().to_string(),
            Rule::value_or_var => value = parse_variable_value(inner).expect("Didn't parse"),
            _ => {
                dbg!(inner);
                panic!("Unexpected rule");
            }
        }
    }

    VariableDecl { name, value }
}

fn parse_file<'a>(pair: Pair<'a, Rule>) -> FileDesc {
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
                            ensure = parse_variable_value(inner.into_inner().next().unwrap())
                        }
                        Rule::file_prop => {
                            for inner in inner.into_inner() {
                                match inner.as_rule() {
                                    Rule::owner => {
                                        owner =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                    }
                                    Rule::group => {
                                        group =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                    }
                                    Rule::mode => {
                                        mode =
                                            parse_variable_value(inner.into_inner().next().unwrap())
                                    }
                                    _ => {
                                        dbg!(inner);
                                        panic!("Looking at something I don't expect");
                                    }
                                }
                            }
                        }
                        _ => {
                            dbg!(inner);
                            panic!("Looking at something I don't expect");
                        }
                    }
                }
            }
            _ => {
                dbg!(inner);
                panic!("Looking at something I don't expect");
            }
        }
    }

    FileDesc {
        typ: Type::File,
        ensure,
        filename,
        owner,
        group,
        mode,
    }
}

fn main() {
    let input = r#"
        $user = "bruce"

        file { $name:
          ensure => "file",
          owner  => $user,
          group  => {
            "hello" => "doggy name is ${user}",
            chansey => 6
            },
          mode   => $mode,
        }
    "#;

    let parsed = DSLParser::parse(Rule::program, input)
        .inspect_err(|e| eprintln!("{:#?}", e))
        .expect("Failed to parse")
        .next()
        .unwrap();

    let mut variable = None;
    let mut file = None;

    for inner in parsed.into_inner() {
        match inner.as_rule() {
            Rule::variable_decl => variable = Some(parse_variable(inner)),
            Rule::file_decl => file = Some(parse_file(inner)),
            Rule::EOI => {}
            _ => {
                dbg!(inner);
            }
        }
    }

    dbg!(variable);
    dbg!(file);
}
