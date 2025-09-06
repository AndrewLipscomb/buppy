#![allow(dead_code)]

pub mod files;
pub mod variables;

use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "dsl.pest"] // grammar file included below
struct DSLParser;

// fn main() {
//     let input = r#"
//         $user = "bruce"

//         file { $name:
//           ensure => "file",
//           owner  => $user,
//           group  => {
//             "hello" => "doggy name is ${user}",
//             chansey => 6
//             },
//           mode   => $mode,
//         }
//     "#;

//     let parsed = DSLParser::parse(Rule::program, input)
//         .inspect_err(|e| eprintln!("{:#?}", e))
//         .expect("Failed to parse")
//         .next()
//         .unwrap();

//     let mut variable_map = VariableMap::new();

//     let mut file = None;

//     for inner in parsed.into_inner() {
//         match inner.as_rule() {
//             Rule::variable_decl => {
//                 let variable = parse_variable(inner);
//                 variable_map.insert(variable.name, variable.value);
//             }
//             Rule::file_decl => file = Some(parse_file(inner)),
//             Rule::EOI => {}
//             _ => {
//                 dbg!(inner);
//             }
//         }
//     }

//     dbg!(variable_map);
//     dbg!(file);
// }
