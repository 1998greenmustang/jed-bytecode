use jed::operation::Operation;
use pest::iterators::Pair;

use crate::parser::Rule;

pub fn generate(ast: Pair<Rule>) -> Vec<Operation> {
    let code = vec![];
    for thing in ast {}
    code
}
