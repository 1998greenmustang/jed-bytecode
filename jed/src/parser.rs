use pest::{
    error::{Error, ErrorVariant},
    iterators::{Pair, Pairs},
};
use pest_derive::Parser;
use std::str::FromStr;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct JedParser;

#[derive(Debug)]
pub enum Kind {
    List(Box<Kind>),
    Int,
    Float,
    Function,
    Todo,
    User(String),
    Union(Vec<Kind>),
}

impl From<Pair<'_, Rule>> for Kind {
    fn from(value: Pair<Rule>) -> Self {
        let mut inner = value.into_inner();
        if inner.len() == 1 {
            let kind = inner.next().unwrap();
            match kind.as_str() {
                "Int" => Kind::Int,
                e => todo!("{}", e),
            }
        } else {
            Self::Todo
        }
    }
}

#[derive(Debug)]
pub enum UnaryOpKind {
    Not,
    BinNot,
}

impl From<Pair<'_, Rule>> for UnaryOpKind {
    fn from(value: Pair<Rule>) -> Self {
        match value.as_str() {
            "!" => UnaryOpKind::Not,
            "~" => UnaryOpKind::BinNot,
            e => todo!("{}", e),
        }
    }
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

impl From<Pair<'_, Rule>> for BinaryOpKind {
    fn from(value: Pair<Rule>) -> Self {
        match value.as_str() {
            "+" => BinaryOpKind::Add,
            "-" => BinaryOpKind::Sub,
            "*" => BinaryOpKind::Mul,
            "/" => BinaryOpKind::Div,
            "&&" => BinaryOpKind::And,
            "||" => BinaryOpKind::Or,
            "%" => BinaryOpKind::Mod,
            "**" => BinaryOpKind::Pow,
            "==" => BinaryOpKind::Eq,
            "<" => BinaryOpKind::Less,
            ">" => BinaryOpKind::Great,
            "<=" => BinaryOpKind::LessEq,
            ">=" => BinaryOpKind::GreatEq,
            "!=" => BinaryOpKind::NotEq,
            "^" => BinaryOpKind::BinXor,
            "|" => BinaryOpKind::BinOr,
            "&" => BinaryOpKind::BinAnd,
            "<<" => BinaryOpKind::BinShl,
            ">>" => BinaryOpKind::BinShr,
            e => todo!("{}", e),
        }
    }
}

#[derive(Debug)]
pub enum AstNode {
    End,
    Program(Vec<AstNode>),
    Block(Vec<AstNode>),
    Bool(bool),
    Str(String),
    Int(i64),
    Float(f64),
    Ident(String),
    Unary(UnaryOpKind, Box<AstNode>),
    Binary(BinaryOpKind, Box<AstNode>, Box<AstNode>),
    // ident, kind, node
    Assignment(Box<AstNode>, Kind, Box<AstNode>),
    // return, args, block
    Function(Kind, Vec<AstNode>, Box<AstNode>),
    // condition, then, else
    If(Box<AstNode>, Box<AstNode>, Option<Box<AstNode>>),
    Return(Box<AstNode>),
    // ident or function, args
    Call(Box<AstNode>, Box<AstNode>),
}

impl From<Pair<'_, Rule>> for AstNode {
    fn from(value: Pair<Rule>) -> Self {
        match value.as_rule() {
            Rule::String => todo!(),
            Rule::Int => todo!(),
            Rule::Float => todo!(),
            Rule::List => todo!(),
            Rule::Boolean => todo!(),
            Rule::Ident => todo!(),
            Rule::TypeIdent => todo!(),
            Rule::Assignment => todo!(),
            Rule::TypeAssignment => todo!(),
            Rule::TypeExpr => todo!(),
            Rule::TypeGenerics => todo!(),
            Rule::Call => todo!(),
            Rule::CallNormal => todo!(),
            Rule::CallLeft => todo!(),
            Rule::CallRight => todo!(),
            Rule::Arguments => todo!(),
            Rule::Arg => todo!(),
            Rule::Function => todo!(),
            Rule::Macro => todo!(),
            Rule::If => todo!(),
            Rule::Block => todo!(),
            Rule::Statement => todo!(),
            Rule::Include => todo!(),
            Rule::Expr => todo!(),
            Rule::BaseExpr => todo!(),
            Rule::Return => todo!(),
            Rule::Internal => todo!(),
            Rule::Unary => todo!(),
            Rule::Binary => todo!(),
            Rule::Program => AstNode::program(&mut value.into_inner()),
            _ => todo!("{:?}", value.as_rule()),
        }
    }
}

impl<'a> AstNode {
    pub fn program(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Program(
            pairs
                .map(|pair| match pair.as_rule() {
                    Rule::Include => AstNode::include(&mut pair.into_inner()),
                    Rule::Assignment => AstNode::assignment(&mut pair.into_inner()),
                    Rule::If => AstNode::iff(&mut pair.into_inner()),
                    Rule::Expr => AstNode::expr(&mut pair.into_inner()),
                    Rule::EOI => AstNode::End,
                    _ => unreachable!("{:?}", pair),
                })
                .collect(),
        )
    }
    // Block = { "{" ~ (Statement | (Return ~ (";")?))* ~ "}" }
    pub fn block(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Block(
            pairs
                .clone()
                .map(|pair| match pair.as_rule() {
                    Rule::Include => AstNode::include(&mut pair.into_inner()),
                    Rule::Assignment => AstNode::assignment(&mut pair.into_inner()),
                    Rule::If => AstNode::iff(&mut pair.into_inner()),
                    Rule::Expr => AstNode::expr(&mut pair.into_inner()),
                    Rule::Return => AstNode::ret(&mut pair.into_inner()),
                    e => unreachable!("{e:?}"),
                })
                .collect(),
        )
    }
    pub fn boolean(pairs: &mut Pairs<Rule>) -> Self {
        match pairs.as_str() {
            "true" => AstNode::Bool(true),
            "false" => AstNode::Bool(false),
            _ => unreachable!(),
        }
    }
    pub fn string(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Str(pairs.as_str().split('"').nth(1).unwrap().to_owned())
    }
    pub fn integer(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Int(i64::from_str_radix(dbg!(pairs.as_str()), 10).unwrap())
    }
    pub fn float(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Float(f64::from_str(pairs.as_str()).unwrap())
    }
    pub fn ident(pairs: &mut Pairs<Rule>) -> Self {
        AstNode::Ident(pairs.as_str().into())
    }
    pub fn unary(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn binary(pairs: &mut Pairs<Rule>) -> Self {
        // BinaryExpr = { BaseExpr ~ Binary ~ BaseExpr }
        todo!("{:?}", pairs)
    }
    // ident, nodef
    pub fn assignment(pairs: &mut Pairs<Rule>) -> Self {
        // Assignment = { Ident ~ (":" ~ TypeExpr)? ~ "=" ~ ((Expr ~ ";") | (Function ~ (";")?) | (Macro ~ (";")?)) }
        let mut iter = pairs.clone().into_iter();
        let mut kind = Kind::Todo;
        let ident = iter.next().unwrap();
        let value = loop {
            let pair = iter.next().unwrap();
            break match pair.as_rule() {
                Rule::TypeExpr => {
                    kind = pair.into();
                    continue;
                }
                Rule::Expr => AstNode::expr(&mut pair.into_inner()),
                Rule::Function => AstNode::function(&mut pair.into_inner()),
                Rule::Macro => AstNode::macroo(&mut pair.into_inner()),
                _ => unreachable!(),
            };
        };
        AstNode::Assignment(
            Box::new(AstNode::Ident(ident.as_str().into())),
            kind,
            Box::new(value),
        )
    }
    // return, afrgs, block
    pub fn function(pairs: &mut Pairs<Rule>) -> Self {
        let mut pairs = pairs.clone();
        let (kind, args) = {
            match pairs.next() {
                Some(p) if let Rule::TypeExpr = p.as_rule() => {
                    (Some(p.into()), pairs.next().unwrap())
                }
                Some(p) if let Rule::Arguments = p.as_rule() => (None, p),
                _ => unreachable!(),
            }
        };
        let args = args
            .into_inner()
            .map(|x| AstNode::ident(&mut x.into_inner()))
            .collect();
        let block = AstNode::block(&mut pairs.next().unwrap().into_inner());
        let AstNode::Block(block_nodes) = block else {
            unreachable!()
        };
        // first block return should be kind here
        AstNode::Function(
            kind.unwrap_or(Kind::Todo),
            args,
            Box::new(AstNode::block(&mut pairs.next().unwrap().into_inner())),
        )
    }
    pub fn list(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    // condition, then, else
    pub fn iff(pairs: &mut Pairs<Rule>) -> Self {
        // If = { "if" ~ Expr ~ Block ~ ("else" ~ Block)? }
        let condition = pairs.next().unwrap();
        let then = pairs.next().unwrap();
        let els = pairs.next();
        AstNode::If(
            Box::new(AstNode::expr(&mut condition.into_inner())),
            Box::new(AstNode::block(&mut then.into_inner())),
            els.map(|x| Box::new(AstNode::block(&mut x.into_inner()))),
        )
    }
    pub fn type_ident(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn include(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    // Expr = { (UnaryExpr | BinaryExpr | BaseExpr | Block) ~ CallRight* }
    pub fn expr(pairs: &mut Pairs<Rule>) -> Self {
        let base = pairs
            .next()
            .map(|x| {
                let mut base = x.clone().into_inner();
                match dbg!(x).as_rule() {
                    Rule::UnaryExpr if let Ok([op, erand]) = base.next_chunk() => AstNode::Unary(
                        op.into(),
                        Box::new(AstNode::base_expr(&mut erand.into_inner())),
                    ),
                    Rule::BinaryExpr if let Ok([lhs, op, rhs]) = base.next_chunk() => {
                        AstNode::Binary(
                            op.into(),
                            Box::new(AstNode::base_expr(&mut lhs.into_inner())),
                            Box::new(AstNode::base_expr(&mut rhs.into_inner())),
                        )
                    }
                    Rule::BaseExpr => AstNode::base_expr(&mut base),
                    Rule::Block => AstNode::block(&mut base),
                    _ => unreachable!(),
                }
            })
            .unwrap();

        if let Some(call_right) = pairs.next() {
            // this needs to loop
            let mut inner = call_right.into_inner().next().unwrap();
            AstNode::Call(
                Box::new(base),
                Box::new(match inner.as_rule() {
                    Rule::Function => AstNode::function(&mut inner.into_inner()),
                    Rule::Ident => AstNode::Ident(inner.to_string()),
                    e => unreachable!("{:?}", e),
                }),
            )
        } else {
            base
        }
    }
    pub fn type_assignment(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn type_expr(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn base_expr(pairs: &mut Pairs<Rule>) -> Self {
        // BaseExpr = { (Call | Term | Literal | Internal) }
        let base = pairs.next().unwrap();
        match base.as_rule() {
            Rule::Call => AstNode::call(&mut base.into_inner()),
            Rule::Ident => AstNode::ident(&mut base.into_inner()),
            Rule::Internal => AstNode::internal(&mut base.into_inner()),
            Rule::String => AstNode::Str(pairs.as_str().split('"').nth(1).unwrap().to_owned()),
            Rule::Int => AstNode::Int(i64::from_str_radix(dbg!(base.as_str()), 10).unwrap()),
            Rule::Float => AstNode::Float(f64::from_str(pairs.as_str()).unwrap()),
            Rule::List => AstNode::list(&mut base.into_inner()),
            Rule::Boolean => match base.as_str() {
                "true" => AstNode::Bool(true),
                "false" => AstNode::Bool(false),
                e => unreachable!("{}", e),
            },
            e => unreachable!("{:?}", e),
        }
    }
    pub fn call(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn call_right(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn macroo(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn statement(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn ret(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
    pub fn internal(pairs: &mut Pairs<Rule>) -> Self {
        todo!("{:?}", pairs)
    }
}
