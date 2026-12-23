use jed_bytecode::span::Span;
use pest::iterators::{Pair, Pairs};
use pest_derive::Parser;
use std::{fmt::Display, str::FromStr};

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct JedParser;

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    List(Box<Kind>),
    Int,
    Float,
    Function,
    Todo,
    User(String),
    Union(Vec<Kind>),
    Nothing,
}

impl From<Pair<'static, Rule>> for Kind {
    fn from(value: Pair<'static, Rule>) -> Self {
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

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOpKind {
    Not,
    BitNot,
    Spread,
}

impl From<UnaryOpKind> for jed_bytecode::UnOpKind {
    fn from(value: UnaryOpKind) -> Self {
        match value {
            UnaryOpKind::Not => jed_bytecode::UnOpKind::Not,
            UnaryOpKind::BitNot => jed_bytecode::UnOpKind::BitwiseNot,
            UnaryOpKind::Spread => jed_bytecode::UnOpKind::Spread,
        }
    }
}

impl Display for UnaryOpKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                UnaryOpKind::Not => "!",
                UnaryOpKind::BitNot => "~",
                UnaryOpKind::Spread => "...",
            }
        )
    }
}

impl From<Pair<'static, Rule>> for UnaryOpKind {
    fn from(value: Pair<'static, Rule>) -> Self {
        match value.as_str() {
            "!" => UnaryOpKind::Not,
            "~" => UnaryOpKind::BitNot,
            "..." => UnaryOpKind::Spread,
            e => todo!("{}", e),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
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
    BitXor,
    BitOr,
    BitAnd,
    BitShl,
    BitShr,
}

impl From<BinaryOpKind> for jed_bytecode::BinOpKind {
    fn from(value: BinaryOpKind) -> Self {
        match value {
            BinaryOpKind::Add => jed_bytecode::BinOpKind::Add,
            BinaryOpKind::Sub => jed_bytecode::BinOpKind::Sub,
            BinaryOpKind::Mul => jed_bytecode::BinOpKind::Mul,
            BinaryOpKind::Div => jed_bytecode::BinOpKind::Div,
            BinaryOpKind::And => jed_bytecode::BinOpKind::And,
            BinaryOpKind::Or => jed_bytecode::BinOpKind::Or,
            BinaryOpKind::Mod => jed_bytecode::BinOpKind::Mod,
            BinaryOpKind::Pow => jed_bytecode::BinOpKind::Power,
            BinaryOpKind::Eq => jed_bytecode::BinOpKind::Eq,
            BinaryOpKind::Less => jed_bytecode::BinOpKind::Lesser,
            BinaryOpKind::Great => jed_bytecode::BinOpKind::Greater,
            BinaryOpKind::LessEq => jed_bytecode::BinOpKind::LessEq,
            BinaryOpKind::GreatEq => jed_bytecode::BinOpKind::GreatEq,
            // BinaryOpKind::NotEq => jed_bytecode::BinOpKind::NotEq,
            BinaryOpKind::BitXor => jed_bytecode::BinOpKind::Xor,
            BinaryOpKind::BitOr => jed_bytecode::BinOpKind::BitOr,
            BinaryOpKind::BitAnd => jed_bytecode::BinOpKind::BitAnd,
            BinaryOpKind::BitShl => jed_bytecode::BinOpKind::BitShLeft,
            BinaryOpKind::BitShr => jed_bytecode::BinOpKind::BitShRight,
            e => todo!("{e:?}"),
        }
    }
}

impl Display for BinaryOpKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                BinaryOpKind::Add => "+",
                BinaryOpKind::Sub => "-",
                BinaryOpKind::Mul => "*",
                BinaryOpKind::Div => "/",
                BinaryOpKind::And => "&&",
                BinaryOpKind::Or => "||",
                BinaryOpKind::Mod => "%",
                BinaryOpKind::Pow => "**",
                BinaryOpKind::Eq => "==",
                BinaryOpKind::Less => "<",
                BinaryOpKind::Great => ">",
                BinaryOpKind::LessEq => "<=",
                BinaryOpKind::GreatEq => ">=",
                BinaryOpKind::NotEq => "!=",
                BinaryOpKind::BitXor => "^",
                BinaryOpKind::BitOr => "|",
                BinaryOpKind::BitAnd => "&",
                BinaryOpKind::BitShl => "<<",
                BinaryOpKind::BitShr => ">>",
            }
        )
    }
}

impl From<Pair<'static, Rule>> for BinaryOpKind {
    fn from(value: Pair<'static, Rule>) -> Self {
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
            "^" => BinaryOpKind::BitXor,
            "|" => BinaryOpKind::BitOr,
            "&" => BinaryOpKind::BitAnd,
            "<<" => BinaryOpKind::BitShl,
            ">>" => BinaryOpKind::BitShr,
            e => todo!("{}", e),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub span: Span,
    pub data: NodeData,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NodeData {
    End,
    Program(Vec<Node>),
    Block(Vec<Node>),
    Bool(bool),
    Str(String),
    Int(i64),
    Float(f64),
    Ident(String),
    ListConstructor(Box<Node>, Box<Node>),
    ListLiteral(Vec<Node>),
    Unary(UnaryOpKind, Box<Node>),
    Binary(BinaryOpKind, Box<Node>, Box<Node>),
    // ident, kind, node
    Assignment(Box<Node>, Kind, Box<Node>),
    // return, args, block
    Function(Kind, Vec<Node>, Box<Node>),
    // condition, then, else
    If(Box<Node>, Box<Node>, Option<Box<Node>>),
    For(Box<Node>, Box<Node>, Box<Node>),
    Return(Box<Node>),
    // ident or function, args
    Call(Box<Node>, Vec<Node>),
    Include(String),
    Range(Box<Node>, Option<Box<Node>>, Option<Box<Node>>),
    Subscript(Box<Node>, Box<Node>, Option<Box<Node>>, Option<Box<Node>>),
    Internal(String),
    Break,
    Continue,
}

impl From<Pair<'static, Rule>> for Node {
    fn from(value: Pair<'static, Rule>) -> Self {
        let span = value.as_span();
        match value.as_rule() {
            Rule::Program => Node::program(value),
            _ => todo!("{:?}", value.as_rule()),
        }
    }
}

impl Node {
    pub fn as_string(&self) -> String {
        match self.data.clone() {
            NodeData::End => todo!(),
            NodeData::Program(ast_nodes) => todo!(),
            NodeData::Block(ast_nodes) => todo!(),
            NodeData::Bool(v) => format!("{v}"),
            NodeData::Str(v) => format!("{v}"),
            NodeData::Int(v) => format!("{v}"),
            NodeData::Float(v) => format!("{v}"),
            NodeData::Ident(v) => format!("{v}"),
            NodeData::Unary(unary_op_kind, ast_node) => todo!(),
            NodeData::Binary(binary_op_kind, ast_node, ast_node1) => todo!(),
            NodeData::Assignment(ast_node, kind, ast_node1) => todo!(),
            NodeData::Function(kind, ast_nodes, ast_node) => todo!(),
            NodeData::If(ast_node, ast_node1, ast_node2) => todo!(),
            NodeData::Return(ast_node) => todo!(),
            NodeData::Call(ast_node, ast_node1) => todo!(),
            NodeData::Include(_) => todo!(),
            NodeData::ListConstructor(ast_node, ast_node1) => todo!(),
            NodeData::ListLiteral(ast_nodes) => todo!(),
            NodeData::Range(ast_node, ast_node1, ast_node2) => todo!(),
            NodeData::For(ast_node, ast_node1, ast_node2) => todo!(),
            NodeData::Subscript(ast_node, ast_node1, ast_node2, ast_node3) => todo!(),
            NodeData::Internal(_) => todo!(),
            NodeData::Break => todo!(),
            NodeData::Continue => todo!(),
        }
    }

    pub fn find_literals(&self) -> Vec<Node> {
        match self.data.clone() {
            NodeData::End | NodeData::Ident(_) | NodeData::Include(_) | NodeData::Internal(_) => {
                vec![]
            }
            NodeData::Program(ast_nodes)
            | NodeData::Block(ast_nodes)
            | NodeData::Call(_, ast_nodes)
            | NodeData::ListLiteral(ast_nodes) => ast_nodes
                .iter()
                .map(|x| x.find_literals())
                .flatten()
                .collect(),
            NodeData::Bool(_) | NodeData::Str(_) | NodeData::Int(_) | NodeData::Float(_) => {
                vec![self.clone()]
            }
            NodeData::Break | NodeData::Continue => vec![],
            NodeData::Unary(_, ast_node) => ast_node.find_literals(),
            NodeData::Binary(_, ast_node, ast_node1)
            | NodeData::ListConstructor(ast_node, ast_node1) => {
                let mut vec = ast_node.find_literals();
                vec.append(&mut ast_node1.find_literals());
                vec
            }
            NodeData::For(ast_node, ast_node1, ast_node2) => {
                let mut vec = ast_node.find_literals();
                vec.append(&mut ast_node1.find_literals());
                vec.append(&mut ast_node2.find_literals());
                vec
            }
            NodeData::Assignment(_, _, ast_node)
            | NodeData::Function(_, _, ast_node)
            | NodeData::Return(ast_node) => ast_node.find_literals(),
            NodeData::If(ast_node, ast_node1, maybe_node) => {
                let mut vec = ast_node.find_literals();
                vec.append(&mut ast_node1.find_literals());
                if let Some(ast_node2) = maybe_node {
                    vec.append(&mut ast_node2.find_literals());
                }
                vec
            }
            NodeData::Range(ast_node, maybe_node1, maybe_node2) => {
                let mut vec = ast_node.find_literals();
                if let Some(ast_node1) = maybe_node1 {
                    vec.append(&mut ast_node1.find_literals());
                }
                if let Some(ast_node2) = maybe_node2 {
                    vec.append(&mut ast_node2.find_literals());
                }
                vec
            }
            NodeData::Subscript(ast_node, ast_node1, maybe_node1, maybe_node2) => {
                let mut vec = ast_node.find_literals();
                vec.append(&mut ast_node1.find_literals());
                if let Some(ast_node2) = maybe_node1 {
                    vec.append(&mut ast_node2.find_literals());
                }
                if let Some(ast_node3) = maybe_node2 {
                    vec.append(&mut ast_node3.find_literals());
                }
                vec
            }
        }
    }

    pub fn program(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Self {
            span,
            data: NodeData::Program(
                pair.into_inner()
                    .map(|pair| match pair.as_rule() {
                        Rule::Include => Node::include(pair),
                        Rule::Assignment => Node::assignment(pair),
                        Rule::If => Node::iff(pair),
                        Rule::Expr => Node::expr(pair),
                        Rule::For => Node::forr(pair),
                        Rule::EOI => Node {
                            data: NodeData::End,
                            span: span.into(),
                        },
                        _ => unreachable!("{:?}", pair),
                    })
                    .collect(),
            ),
        }
    }
    pub fn forr(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        let ident = {
            let pair = pairs.next().unwrap();
            Box::new(Node {
                data: NodeData::Ident(pair.as_str().into()),
                span: pair.as_span().into(),
            })
        };
        let expr = pairs.next().unwrap();
        let expr = Box::new(Node::expr(expr));
        let block = pairs.next().unwrap();
        let block = Box::new(Node::block(block));
        Node {
            data: NodeData::For(ident, expr, block),
            span,
        }
    }
    // Block = { "{" ~ (Statement | (Return ~ (";")?))* ~ "}" }
    pub fn block(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Block(
                pair.into_inner()
                    .map(|pair| match pair.as_rule() {
                        // Rule::Descriptor => NodeData::descriptor(&mut pair.into_inner()),
                        Rule::Include => Node::include(pair),
                        Rule::Assignment => Node::assignment(pair),
                        Rule::If => Node::iff(pair),
                        Rule::Expr => Node::expr(pair),
                        Rule::Return => Node::ret(pair),
                        Rule::For => Node::forr(pair),
                        Rule::Continue => Node {
                            span,
                            data: NodeData::Continue,
                        },
                        Rule::Break => Node {
                            span,
                            data: NodeData::Break,
                        },
                        e => unreachable!("{e:?}, {pair}"),
                    })
                    .collect(),
            ),
        }
    }
    pub fn boolean(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        match pair.as_str() {
            "true" => Node {
                span,
                data: NodeData::Bool(true),
            },
            "false" => Node {
                span,
                data: NodeData::Bool(false),
            },
            _ => unreachable!(),
        }
    }
    pub fn string(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Str(pair.as_str().split('"').nth(1).unwrap().to_owned()),
        }
    }
    pub fn integer(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Int(i64::from_str_radix(pair.as_str(), 10).unwrap()),
        }
    }
    pub fn float(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Float(f64::from_str(pair.as_str()).unwrap()),
        }
    }
    pub fn ident(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Ident(pair.as_str().trim().into()),
        }
    }
    pub fn unary(pair: Pair<'static, Rule>) -> Self {
        todo!("{:?}", pair)
    }
    pub fn binary(pair: Pair<'static, Rule>) -> Self {
        // BinaryExpr = { BaseExpr ~ Binary ~ BaseExpr }
        todo!("{:?}", pair)
    }
    // ident, nodef
    pub fn assignment(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        // Assignment = { Ident ~ (":" ~ TypeExpr)? ~ "=" ~ ((Expr ~ ";") | (Function ~ (";")?) | (Macro ~ (";")?)) }
        let mut iter = pair.into_inner();
        let mut kind = Kind::Todo;
        let ident = iter.next().unwrap();
        let ident = match ident.as_rule() {
            Rule::Ident => Node::ident(ident),
            Rule::Subscript => Node::subscript(ident),
            _ => unreachable!(),
        };
        let value = loop {
            let pair = iter.next().unwrap();
            break match pair.as_rule() {
                Rule::TypeExpr => {
                    kind = pair.into();
                    continue;
                }
                Rule::Expr => Node::expr(pair),
                Rule::Function => Node::function(pair),
                // Rule::Macro => Node::macroo(pair),
                _ => unreachable!(),
            };
        };
        Node {
            span,
            data: NodeData::Assignment(Box::new(ident), kind, Box::new(value)),
        }
    }
    // return, afrgs, block
    pub fn function(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        let args = pairs
            .next()
            .unwrap()
            .into_inner()
            .map(|x| Node::ident(x.into_inner().nth(0).unwrap()))
            .collect();

        let (kind, block) = {
            match pairs.next() {
                Some(p) if let Rule::TypeExpr = p.as_rule() => {
                    (Some(p.into()), Node::block(pairs.next().unwrap()))
                }
                Some(p) if let Rule::Block = p.as_rule() => (None, Node::block(p)),
                e => unreachable!("{e:?}"),
            }
        };
        // let NodeData::Block(block_nodes) = block.data else {
        //     unreachable!()
        // };
        // let returned = block_nodes.iter().find(|x| {
        //     if let NodeData::Return(_) = x.data {
        //         true
        //     } else {
        //         false
        //     }
        // });
        let kind = if let Some(kind) = kind {
            kind
        // } else if let Some(_bx) = None {
        //     todo!()
        } else {
            Kind::Nothing
        };
        // first block return should be kind here
        Node {
            span,
            data: NodeData::Function(kind, args, Box::new(block)),
        }
    }
    pub fn list(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::ListLiteral(pair.into_inner().map(|x| Node::expr(x)).collect()),
        }
    }
    // condition, then, else
    pub fn iff(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        let condition = pairs.next().unwrap();
        let then = pairs.next().unwrap();
        let els = pairs.next();
        Node {
            span,
            data: NodeData::If(
                Box::new(Node::expr(condition)),
                Box::new(Node::block(then)),
                els.map(|x| Box::new(Node::block(x))),
            ),
        }
    }
    pub fn type_ident(pair: Pair<'static, Rule>) -> Self {
        todo!("{:?}", pair)
    }
    pub fn include(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Include(pair.into_inner().next().unwrap().as_str().to_owned()),
        }
    }
    pub fn subscript(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        let ident = pairs.next().map(|x| Box::new(Node::ident(x))).unwrap();
        let mut pairs = pairs.map(|x| Box::new(Node::expr(x)));
        let start = pairs.next().unwrap();
        let end = pairs.next();
        let by = pairs.next();
        Node {
            span,
            data: NodeData::Subscript(ident, start, end, by),
        }
    }
    // Expr = { (UnaryExpr | BinaryExpr | BaseExpr | Block) ~ CallRight* }
    pub fn expr(pair: Pair<'static, Rule>) -> Self {
        let mut pairs = pair.into_inner();
        let base = pairs
            .next()
            .map(|x| {
                let rule = x.as_rule();
                let span = x.as_span().into();
                let mut base = x.clone().into_inner();
                match rule {
                    Rule::UnaryExpr if let Ok([op, erand]) = base.next_chunk() => Node {
                        span,
                        data: NodeData::Unary(op.into(), Box::new(Node::base_expr(erand))),
                    },
                    Rule::BinaryExpr if let Ok([lhs, op, rhs]) = base.next_chunk() => Node {
                        span,
                        data: NodeData::Binary(
                            op.into(),
                            Box::new(Node::base_expr(lhs)),
                            Box::new(Node::expr(rhs)),
                        ),
                    },
                    Rule::BaseExpr => Node::base_expr(x),
                    Rule::Block => Node::block(x),
                    Rule::Subscript => Node::subscript(x),
                    _ => unreachable!("{:?}", x.as_rule()),
                }
            })
            .unwrap();

        if let Some(call_right) = pairs.next() {
            // this needs to loop
            let span = call_right.as_span().into();
            let inner = call_right.into_inner().next().unwrap();
            Node {
                span,
                data: NodeData::Call(
                    Box::new(match inner.as_rule() {
                        Rule::Function => Node::function(inner),
                        Rule::Ident => Node::ident(inner),
                        e => unreachable!("{:?}", e),
                    }),
                    vec![base],
                ),
            }
        } else {
            base
        }
    }
    pub fn type_assignment(pair: Pair<'static, Rule>) -> Self {
        todo!("{:?}", pair)
    }
    pub fn type_expr(pair: Pair<'static, Rule>) -> Self {
        todo!("{:?}", pair)
    }
    pub fn list_constructor(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner().map(|x| Node::expr(x));
        let value = Box::new(pairs.next().unwrap());
        let n = Box::new(pairs.next().unwrap());
        Node {
            span,
            data: NodeData::ListConstructor(value, n),
        }
    }
    pub fn range(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner().map(|x| Box::new(Node::expr(x)));
        let start = pairs.next().unwrap();
        let end = pairs.next();
        let by = pairs.next();
        Node {
            span,
            data: NodeData::Range(start, end, by),
        }
    }
    pub fn base_expr(pair: Pair<'static, Rule>) -> Self {
        let mut pairs = pair.into_inner();
        let base = pairs.next().unwrap();
        match base.as_rule() {
            Rule::CallNormal => Node::call_normal(base),
            Rule::CallLeft => Node::call_left(base),
            Rule::Ident => Node::ident(base),
            Rule::Internal => Node::internal(base),
            Rule::String => Node {
                span: base.as_span().into(),
                data: NodeData::Str(base.as_str().into()),
            },
            Rule::Int => Node {
                span: base.as_span().into(),
                data: NodeData::Int(base.as_str().replace("_", "").parse().unwrap()),
            },
            Rule::Float => Node {
                span: base.as_span().into(),
                data: NodeData::Float(f64::from_str(pairs.as_str()).unwrap()),
            },
            Rule::List => Node::list(base),
            Rule::ListConstructor => Node::list_constructor(base),
            Rule::Range => Node::range(base),
            Rule::Boolean => Node {
                span: base.as_span().into(),
                data: match base.as_str() {
                    "true" => NodeData::Bool(true),
                    "false" => NodeData::Bool(false),
                    e => unreachable!("{}", e),
                },
            },
            e => unreachable!("{:?}", e),
        }
    }
    pub fn ret(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        let pair = pair.into_inner().next().unwrap();
        match pair.as_rule() {
            Rule::Expr => Node {
                span,
                data: NodeData::Return(Box::new(Node::expr(pair))),
            },
            _ => unreachable!(),
        }
    }
    pub fn internal(pair: Pair<'static, Rule>) -> Self {
        let span = pair.as_span().into();
        Node {
            span,
            data: NodeData::Internal(pair.as_str().into()),
        }
    }

    fn call_left(pair: Pair<'static, Rule>) -> Node {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        match pairs.nth(0) {
            Some(callee) if callee.as_rule() == Rule::Ident => Node {
                span,
                data: NodeData::Call(
                    Box::new(Node::ident(callee)),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            Some(callee) if callee.as_rule() == Rule::Function => Node {
                span,
                data: NodeData::Call(
                    Box::new(callee.into()),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            Some(callee) if callee.as_rule() == Rule::Macro => Node {
                span,
                data: NodeData::Call(
                    Box::new(callee.into()),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            _ => unreachable!(),
            // CallNormal = { (Ident | Function | Macro) ~ "(" ~ (Expr ~ ("," ~ Expr)*)? ~ (",")? ~ ")" }
        }
    }

    fn call_normal(pair: Pair<'static, Rule>) -> Node {
        let span = pair.as_span().into();
        let mut pairs = pair.into_inner();
        match pairs.nth(0) {
            Some(callee) if callee.as_rule() == Rule::Ident => Node {
                span,
                data: NodeData::Call(
                    Box::new(Node::ident(callee)),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            Some(callee) if callee.as_rule() == Rule::Function => Node {
                span,
                data: NodeData::Call(
                    Box::new(callee.into()),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            Some(callee) if callee.as_rule() == Rule::Macro => Node {
                span,
                data: NodeData::Call(
                    Box::new(callee.into()),
                    pairs.map(|x| Node::expr(x)).collect(),
                ),
            },
            _ => unreachable!(),
        }
        // CallNormal = { (Ident | Function | Macro) ~ "(" ~ (Expr ~ ("," ~ Expr)*)? ~ (",")? ~ ")" }
    }
}
