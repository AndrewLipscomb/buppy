use std::collections::HashMap;

use pest::iterators::Pair;

use crate::Rule;

pub type VariableArray = Vec<VariableValue>;
pub type VariableMap = HashMap<String, VariableValue>;

#[derive(Debug, Clone)]
pub enum VariableValue {
    Invalid,
    VariableReference(String),
    Integer(i64),
    Unsigned(u64),
    Float(f64),
    Boolean(bool),
    String(String),
    Interpolation(StringInterpolation),
    Array(VariableArray),
    Map(VariableMap),
}

pub fn parse_variable_value<'a>(pair: Pair<'a, Rule>) -> Option<VariableValue> {
    assert_eq!(pair.as_rule(), Rule::value_or_var);
    for inner in pair.into_inner() {
        match inner.as_rule() {
            Rule::value_or_var => {
                for inner in inner.into_inner() {
                    let parsed = parse_variable_value(inner);
                    if parsed.is_some() {
                        return parsed;
                    }
                }
            }
            Rule::ident => {
                return Some(VariableValue::VariableReference(
                    inner.as_str().trim().to_string(),
                ));
            }
            Rule::variable => {
                return Some(VariableValue::VariableReference(
                    inner.as_str().trim().to_string(),
                ));
            }
            Rule::string => {
                return Some(parse_string(inner));
            }
            Rule::float => {
                return Some(VariableValue::Float(
                    inner
                        .as_str()
                        .trim()
                        .to_string()
                        .parse::<f64>()
                        .expect("dindn't parse"),
                ));
            }
            Rule::integer => {
                return Some(VariableValue::Integer(
                    inner
                        .as_str()
                        .trim()
                        .to_string()
                        .parse::<i64>()
                        .expect("dindn't parse"),
                ));
            }
            Rule::map => return Some(VariableValue::Map(parse_map(inner))),
            _ => {
                dbg!(inner);
                panic!("Looking at something I don't expect");
            }
        }
    }
    None
}

pub fn parse_map<'a>(pair: Pair<'a, Rule>) -> VariableMap {
    let rule = pair.as_rule();
    if rule != Rule::map {
        panic!("Parse_map can only be called with a Rule::map type");
    }

    let mut map = VariableMap::new();

    for inner in pair.into_inner() {
        assert_eq!(inner.as_rule(), Rule::map_items);
        for item_inner in inner.into_inner() {
            assert_eq!(item_inner.as_rule(), Rule::map_item);
            let mut map_item_iter = item_inner.into_inner().into_iter();
            let map_key = map_item_iter.next().expect("No map key");
            assert_eq!(map_key.as_rule(), Rule::map_key);
            let map_value = map_item_iter.next().expect("No map value");
            assert_eq!(map_value.as_rule(), Rule::value_or_var);
            let map_key = map_key.as_str().to_string();
            let map_value = parse_variable_value(map_value).expect("No map value");
            map.insert(map_key, map_value);
        }
    }

    map
}

pub fn parse_string<'a>(pair: Pair<'a, Rule>) -> VariableValue {
    assert_eq!(pair.as_rule(), Rule::string);

    let inner = pair
        .into_inner()
        .next()
        .expect("No pair to unwrap in parse_string");
    match inner.as_rule() {
        Rule::string_literal => match inner.into_inner().next() {
            Some(value) => VariableValue::String(value.as_str().to_string()),
            None => VariableValue::String(String::new()),
        },
        Rule::string_interp => {
            let mut tokens = vec![];
            for string_part in inner.into_inner() {
                assert_eq!(string_part.as_rule(), Rule::string_part);
                for string_inner in string_part.into_inner() {
                    match string_inner.as_rule() {
                        Rule::interpolation => {
                            let variable_name = string_inner
                                .into_inner()
                                .next()
                                .expect("Didn't get interpolation token")
                                .as_str()
                                .to_string();
                            tokens.push(InterpolationToken::Variable(variable_name));
                        }
                        Rule::string_text => {
                            let text_literal = string_inner.as_str().to_string();
                            tokens.push(InterpolationToken::Literal(text_literal));
                        }
                        _ => {
                            dbg!(string_inner);
                            panic!("Looking at something I don't expect");
                        }
                    }
                }
            }
            VariableValue::Interpolation(StringInterpolation { tokens })
        }
        _ => {
            dbg!(inner);
            panic!("Looking at something I don't expect");
        }
    }
}

#[derive(Debug, Clone)]
pub struct StringInterpolation {
    pub tokens: Vec<InterpolationToken>,
}

#[derive(Debug, Clone)]
pub enum InterpolationToken {
    Literal(String),
    Variable(String),
}
