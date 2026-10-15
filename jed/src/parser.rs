use pest::{
    error::{Error, ErrorVariant},
    iterators::Pair,
};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct JedParser;

#[derive(Debug)]
pub enum Kind {
    List(Vec<Kind>),
    Int,
    Float,
    Function,
    Todo,
    User(String),
}

#[derive(Debug)]
pub enum UnaryOpKind {
    Not,
    BinNot,
}

#[derive(Debug)]
pub enum BinaryOpKind {
    Add,
    Sub,
    Mul,
    Div,
    And,
    Or,
    Mod,
    Pow,
    Eq,
    Less,
    Great,
    LessEq,
    GreatEq,
    NotEq,
    BinXor,
    BinOr,
    BinAnd,
    BinShl,
    BinShr,
}
#[derive(Debug)]
pub enum AstNode {
    Program(Vec<AstNode>),
    Block(Vec<AstNode>),
    Bool(bool),
    Str(String),
    Int(i64),
    Float(f64),
    Ident(Kind, String),
    Unary(UnaryOpKind, Box<AstNode>),
    Binary(BinaryOpKind, Box<AstNode>, Box<AstNode>),
    // ident, node
    Assignment(Box<AstNode>, Box<AstNode>),
    // return, args, block
    Function(Kind, Vec<AstNode>, Box<AstNode>),
    // condition, then, else
    If(Box<AstNode>, Box<AstNode>, Option<Box<AstNode>>),
    // ident or function, args
    Call(Box<AstNode>, Vec<AstNode>),
}

// pub fn astify<'a, T: Iterator<Item = Pair<'a, Rule>>>(
//     pairs: &mut T,
// ) -> Result<Vec<AstNode>, Error<Rule>> {
//     let mut ast = vec![];
//     while let Some(pair) = pairs.next() {
//         match pair.as_rule() {
//             Rule::fun_def => ast.push({
//                 let mut inner = pair.into_inner();
//                 if let Some(_fun) = inner.next()
//                     && let Some(name) = inner.next()
//                     && let Some(params) = inner.next()
//                     && let Some(expr) = inner.next()
//                 {
//                     AstNode::Function(
//                         name.as_str().to_owned(),
//                         astify(&mut params.into_inner())?,
//                         Box::new(AstNode::Expr(astify(&mut expr.into_inner())?)),
//                     )
//                 } else {
//                     unreachable!()
//                 }
//             }),
//             Rule::number => ast.push(AstNode::Number(pair.as_str().to_owned())),
//             Rule::ident => ast.push(AstNode::Ident(pair.as_str().to_owned())),
//             // Rule::symbol => ast.push(AstNode::Ident(Ident::Symbol(pair.as_str().to_owned()))),
//             Rule::string => ast.push(AstNode::String(pair.as_str().to_string())),
//             Rule::expr => {
//                 ast.push(AstNode::Expr(astify(&mut pair.into_inner())?));
//             }
//             Rule::call => {
//                 ast.push(AstNode::Call(astify(&mut pair.into_inner())?));
//             }
//             Rule::program => ast.push(AstNode::Program(astify(&mut pair.into_inner())?)),
//             Rule::EOI => break,
//             _ => todo!("{:?}", pair.as_rule()),
//         }
//     }
//     Ok(ast)
// }
