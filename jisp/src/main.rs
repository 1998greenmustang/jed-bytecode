use crate::parser::{LispParser, Rule, astify};
use pest::Parser;

// mod ast;
// mod codegen;
mod parser;

fn main() {
    let file = std::fs::read_to_string("./example.jisp").expect("my fileeeee");
    let file = LispParser::parse(Rule::program, &file);
    match file {
        Ok(mut pairs) => {
            println!("{}", pairs.to_json());
            let mut pairs2 = pairs.filter(|p| p.as_rule() != Rule::COMMENT);
            let ast = astify(&mut pairs2);
            println!("{:?}", ast);
        }
        Err(e) => eprintln!("{}", e),
    }

    // let code = codegen::generate(file);
}
