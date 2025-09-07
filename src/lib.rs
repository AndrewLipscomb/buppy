#![allow(dead_code)]

pub mod resources;
pub mod variables;

use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "dsl.pest"] // grammar file included below
pub struct DSLParser;
