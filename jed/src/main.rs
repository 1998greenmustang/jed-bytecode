use pest::Parser;

use crate::parser::{JedParser, Rule};

mod parser;

#[derive(Copy, Clone)]
enum Data {
    Float(f64),
}

fn main() {
    let file = std::fs::read_to_string("examples/simple.jed").expect("my fileeeee");
    let file = JedParser::parse(Rule::Program, &file);
    match file {
        Ok(mut pairs) => {
            println!("{}", pairs.to_json());

            // let ast = astify(&mut pairs2);
            println!("{:?}", pairs);
        }
        Err(e) => eprintln!("{}", e),
    }
}
